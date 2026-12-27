use crate::regions::Regions;
use browser_application::frame::Frame;
use dioxus::prelude::{
    Attribute, Callback, Element, Props, component, dioxus_core, dioxus_elements, dioxus_signals,
    rsx,
};
use dioxus_primitives::dialog::{DialogContent, DialogRoot};

#[derive(Props, Clone, PartialEq)]
pub struct DialogModel<FrameType: Frame<Output = Element>> {
    #[props(default)]
    frame: FrameType,
    open_state: bool,
    open_state_change: Callback<bool>,
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
}

#[component]
pub fn Dialog<FrameType: Frame<Output = Element>>(props: DialogModel<FrameType>) -> Element {
    let DialogModel {
        frame,
        open_state,
        open_state_change,
        attributes,
    } = props;
    rsx! {
        DialogRoot {
            open: open_state,
            on_open_change: open_state_change,
            DialogContent { attributes, Regions { frame } }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regions::tests::fixture::RegionsFrame;

    mod helper {
        use super::*;
        use dioxus::prelude::{GlobalAttributesExtension, VirtualDom};

        #[component]
        fn DialogPage(open_state: bool) -> Element {
            rsx! {
                Dialog {
                    frame: RegionsFrame,
                    open_state,
                    open_state_change: Callback::default(),
                    class: "dialog",
                }
            }
        }

        pub(super) fn render_dialog(open_state: bool) -> String {
            let props = DialogPageProps { open_state };
            let mut document = VirtualDom::new_with_props(DialogPage, props);
            document.rebuild_to_vec();
            document.render_immediate_to_vec();
            dioxus_ssr::render(&document)
        }
    }

    #[test]
    fn an_open_dialog_shows_the_regions_in_the_element_with_the_role_and_the_class() {
        let document = helper::render_dialog(true);

        assert!(document.contains(r#"role="dialog""#), "{document}");
        assert!(document.contains(r#"class="dialog""#), "{document}");
        assert!(
            document.contains("<p>header</p><p>body</p><p>footer</p>"),
            "{document}"
        );
    }

    #[test]
    fn a_closed_dialog_shows_nothing() {
        let document = helper::render_dialog(false);

        assert!(!document.contains("dialog"), "{document}");
    }
}
