use dioxus::prelude::{ReadableExt, Signal, WritableExt};
use domain_driven_design_core::adapter::Adapter;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use domain_driven_design_core::port::{DrivenPort, Port};
use toast_application::queue_store;
use toast_core_queue::Queue;

#[derive(Clone, Debug, PartialEq, Copy)]
pub struct QueueStore {
    queue_signal: Signal<Queue>,
}

impl Layer for QueueStore {
    type Layer = InfrastructureLayer;
}

impl Adapter for QueueStore {}

impl Port for QueueStore {}

impl DrivenPort for QueueStore {}

impl From<()> for QueueStore {
    fn from(_: ()) -> Self {
        let queue = Queue::default();
        let queue_signal = Signal::new(queue);
        Self { queue_signal }
    }
}

impl queue_store::QueueStore for QueueStore {
    fn read_queue(&self) -> Queue {
        self.queue_signal.peek().clone()
    }

    fn observe_queue(&self) -> Queue {
        self.queue_signal.read().clone()
    }

    fn save_queue(&self, queue: Queue) {
        let Self { mut queue_signal } = *self;
        queue_signal.set(queue);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::prelude::*;
    use domain_driven_design_core::command::SynchronousCommandHandler;
    use domain_driven_design_core::query::SynchronousQueryHandler;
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

        pub(super) fn render_document(document: &mut VirtualDom) -> String {
            document.render_immediate_to_vec();
            dioxus_ssr::render(document)
        }
    }

    #[test]
    fn every_change_of_the_queue_renders_the_toasts_again() {
        let mut document = VirtualDom::new(helper::ToastList);
        document.rebuild_to_vec();
        let announcer: Announcer<QueueStore> = document.in_scope(ScopeId::APP, use_context);
        let title = String::from("The file is saved");
        let announcement = Announcement::from((Status::Success, title));

        document.in_scope(ScopeId::APP, || announcer.dispatch_command(announcement));
        let toast_document = helper::render_document(&mut document);
        let toasts = Vec::from_iter(announcer.resolve_query(ToastQuery));
        let identifier = toasts.first().map(Toast::identifier).unwrap();
        let dismissal = Dismissal::from(identifier);
        document.in_scope(ScopeId::APP, || announcer.dispatch_command(dismissal));
        let empty_document = helper::render_document(&mut document);

        assert_eq!(toast_document, "<p>The file is saved</p>");
        assert_eq!(empty_document, "");
    }
}
