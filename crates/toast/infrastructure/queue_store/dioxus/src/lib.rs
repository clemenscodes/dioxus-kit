use dioxus::prelude::{ReadableExt, Signal, WritableExt};
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use toast_application::queue_store;
use toast_application::queue_store::record::QueueRecord;

#[derive(Clone, Debug, PartialEq, Copy)]
pub struct QueueStore {
    record_signal: Signal<QueueRecord>,
}

impl Layer for QueueStore {
    type Layer = InfrastructureLayer;
}

impl Adapter for QueueStore {}

impl Port for QueueStore {}

impl DrivenPort for QueueStore {}

impl From<()> for QueueStore {
    fn from(_: ()) -> Self {
        let queue_record = QueueRecord::default();
        let record_signal = Signal::new(queue_record);
        Self { record_signal }
    }
}

impl queue_store::QueueStore for QueueStore {
    fn read_record(&self) -> QueueRecord {
        self.record_signal.peek().clone()
    }

    fn observe_record(&self) -> QueueRecord {
        self.record_signal.read().clone()
    }

    fn save_record(&self, queue_record: QueueRecord) {
        let Self { mut record_signal } = *self;
        record_signal.set(queue_record);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::prelude::*;
    use domain_driven_design_application::command::SynchronousCommandHandler;
    use domain_driven_design_application::query::SynchronousQueryHandler;
    use toast_application::announcement::Announcement;
    use toast_application::announcement::status::Status;
    use toast_application::announcer::Announcer;
    use toast_application::dismissal::Dismissal;
    use toast_application::toast::Toast;
    use toast_application::toast::query::ToastQuery;

    mod helper {
        use super::*;

        #[component]
        pub(super) fn ToastList() -> Element {
            let announcer = use_context_provider(|| Announcer::from(QueueStore::from(())));
            let toasts = announcer.resolve_query(ToastQuery);
            rsx! {
                for toast in toasts {
                    p { key: "{toast.identifier()}", "{toast.title()}" }
                }
            }
        }
    }

    #[test]
    fn every_change_of_the_queue_renders_the_toasts_again() {
        let mut presentation = VirtualDom::new(helper::ToastList);
        presentation.rebuild_to_vec();
        let announcer: Announcer<QueueStore> = presentation.in_scope(ScopeId::APP, use_context);
        let title = String::from("The file is saved");
        let announcement = Announcement::from((Status::Success, title));

        presentation.in_scope(ScopeId::APP, || announcer.dispatch_command(announcement));
        presentation.render_immediate_to_vec();
        let toast_output = dioxus_ssr::render(&presentation);
        let toasts = Vec::from_iter(announcer.resolve_query(ToastQuery));
        let identifier = toasts.first().map(Toast::identifier).unwrap();
        let dismissal = Dismissal::from(identifier);
        presentation.in_scope(ScopeId::APP, || announcer.dispatch_command(dismissal));
        presentation.render_immediate_to_vec();
        let output = dioxus_ssr::render(&presentation);

        assert_eq!(toast_output, "<p>The file is saved</p>");
        assert_eq!(output, "");
    }
}
