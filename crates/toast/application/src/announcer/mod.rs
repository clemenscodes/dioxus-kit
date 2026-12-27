use crate::announcement::Announcement;
use crate::dismissal::Dismissal;
use crate::queue_store::QueueStore;
use crate::toast::list::ToastList;
use crate::toast::query::ToastQuery;
use domain_driven_design_core::application_service::ApplicationService;
use domain_driven_design_core::command::SynchronousCommandHandler;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::query::SynchronousQueryHandler;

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
        let queue = self.queue_store.read_queue();
        let queue = queue.append_announcement(announcement.into());
        self.queue_store.save_queue(queue);
    }
}

impl<QueueStoreType: QueueStore> SynchronousCommandHandler<Dismissal>
    for Announcer<QueueStoreType>
{
    type Outcome = ();

    fn dispatch_command(&self, dismissal: Dismissal) {
        let queue = self.queue_store.read_queue();
        let queue = queue.remove_toast(dismissal.identifier().into());
        self.queue_store.save_queue(queue);
    }
}

impl<QueueStoreType: QueueStore> SynchronousQueryHandler<ToastQuery> for Announcer<QueueStoreType> {
    fn resolve_query(&self, _: ToastQuery) -> ToastList {
        let queue = self.queue_store.observe_queue();
        ToastList::from(queue)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::announcement::status::Status;
    use crate::toast::Toast;

    mod helper {
        use domain_driven_design_core::adapter::Adapter;
        use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_core::port::{DrivenPort, Port};
        use std::cell::RefCell;
        use toast_core_queue::Queue;

        #[derive(Debug, Default)]
        pub(super) struct QueueStore {
            queue: RefCell<Queue>,
        }

        impl Layer for QueueStore {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for QueueStore {}

        impl Port for QueueStore {}

        impl DrivenPort for QueueStore {}

        impl crate::queue_store::QueueStore for QueueStore {
            fn read_queue(&self) -> Queue {
                self.queue.borrow().clone()
            }

            fn observe_queue(&self) -> Queue {
                self.read_queue()
            }

            fn save_queue(&self, queue: Queue) {
                self.queue.replace(queue);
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
