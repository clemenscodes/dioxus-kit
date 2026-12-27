use crate::regions::Regions;
use browser_application::frame::Frame;
use dioxus::prelude::{
    Attribute, Element, Props, component, dioxus_core, dioxus_elements, dioxus_signals, rsx,
};

#[derive(Props, Clone, PartialEq)]
pub struct PageModel<FrameType: Frame<Output = Element>> {
    #[props(default)]
    frame: FrameType,
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
}

#[component]
pub fn Page<FrameType: Frame<Output = Element>>(props: PageModel<FrameType>) -> Element {
    let PageModel { frame, attributes } = props;
    rsx! {
        div {
            ..attributes,
            Regions { frame }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regions::tests::fixture::{BodyFrame, RegionsFrame};
    use dioxus::prelude::GlobalAttributesExtension;

    #[test]
    fn a_page_shows_the_regions_of_its_frame_in_their_order_with_its_attributes() {
        let element = rsx! {
            Page { frame: RegionsFrame, class: "page" }
        };

        let document = dioxus_ssr::render_element(element);

        let expectation = r#"<div class="page"><p>header</p><p>body</p><p>footer</p></div>"#;
        assert_eq!(document, expectation);
    }

    #[test]
    fn a_page_of_a_frame_without_a_header_and_a_footer_shows_only_the_body() {
        let element = rsx! {
            Page { frame: BodyFrame }
        };

        let document = dioxus_ssr::render_element(element);

        assert_eq!(document, "<div><p>body</p></div>");
    }
}
