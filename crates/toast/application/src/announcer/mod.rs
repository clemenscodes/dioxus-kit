use crate::announcement::Announcement;
use crate::dismissal::Dismissal;
use crate::queue_store::QueueStore;
use crate::queue_store::record::QueueRecord;
use crate::toast::list::ToastList;
use crate::toast::query::ToastQuery;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::SynchronousQueryHandler;
use toast_core_queue::Queue;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Announcer<QueueStoreType> {
    queue_store: QueueStoreType,
}

impl<QueueStoreType> Layer for Announcer<QueueStoreType> {
    type Layer = ApplicationLayer;
}

impl<QueueStoreType> ApplicationService for Announcer<QueueStoreType> {}

impl<QueueStoreType> From<QueueStoreType> for Announcer<QueueStoreType> {
    fn from(queue_store: QueueStoreType) -> Self {
        Self { queue_store }
    }
}

impl<QueueStoreType: QueueStore> SynchronousCommandHandler<Announcement>
    for Announcer<QueueStoreType>
{
    type Outcome = ();

    fn dispatch_command(&self, announcement: Announcement) {
        let queue = Queue::from(self.queue_store.read_record());
        let queue = queue.append_announcement(announcement.into());
        self.queue_store.save_record(QueueRecord::from(queue));
    }
}

impl<QueueStoreType: QueueStore> SynchronousCommandHandler<Dismissal>
    for Announcer<QueueStoreType>
{
    type Outcome = ();

    fn dispatch_command(&self, dismissal: Dismissal) {
        let queue = Queue::from(self.queue_store.read_record());
        let queue = queue.remove_toast(dismissal.identifier().into());
        self.queue_store.save_record(QueueRecord::from(queue));
    }
}

impl<QueueStoreType: QueueStore> SynchronousQueryHandler<ToastQuery> for Announcer<QueueStoreType> {
    fn resolve_query(&self, _: ToastQuery) -> ToastList {
        let queue_record = self.queue_store.observe_record();
        ToastList::from(queue_record)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::announcement::status::Status;
    use crate::toast::Toast;

    mod helper {
        use crate::queue_store::record::QueueRecord;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};
        use std::cell::RefCell;

        #[derive(Debug, Default)]
        pub(super) struct QueueStore {
            queue_record: RefCell<QueueRecord>,
        }

        impl Layer for QueueStore {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for QueueStore {}

        impl Port for QueueStore {}

        impl DrivenPort for QueueStore {}

        impl crate::queue_store::QueueStore for QueueStore {
            fn read_record(&self) -> QueueRecord {
                self.queue_record.borrow().clone()
            }

            fn observe_record(&self) -> QueueRecord {
                self.read_record()
            }

            fn save_record(&self, queue_record: QueueRecord) {
                self.queue_record.replace(queue_record);
            }
        }
    }

    #[test]
    fn an_announcement_becomes_a_toast_until_its_dismissal() {
        let announcer = Announcer::from(helper::QueueStore::default());
        let title = String::from("The file is saved");
        let announcement = Announcement::from((Status::Success, title));

        announcer.dispatch_command(announcement);
        let toasts = Vec::from_iter(announcer.resolve_query(ToastQuery));
        let identifier = toasts.first().map(Toast::identifier).unwrap();
        announcer.dispatch_command(Dismissal::from(identifier));

        let titles = Vec::from_iter(toasts.iter().map(Toast::title));
        assert_eq!(titles, ["The file is saved"]);
        assert_eq!(announcer.resolve_query(ToastQuery), ToastList::default());
    }
}
