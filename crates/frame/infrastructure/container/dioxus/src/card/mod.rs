use crate::regions::Regions;
use browser_application::frame::Frame;
use dioxus::prelude::{
    Attribute, Element, Props, component, dioxus_core, dioxus_elements, dioxus_signals, rsx,
};

#[derive(Props, Clone, PartialEq)]
pub struct CardModel<FrameType: Frame<Output = Element>> {
    #[props(default)]
    frame: FrameType,
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
}

#[component]
pub fn Card<FrameType: Frame<Output = Element>>(props: CardModel<FrameType>) -> Element {
    let CardModel { frame, attributes } = props;
    rsx! {
        section {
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
    fn a_card_shows_the_regions_of_its_frame_in_their_order_with_its_attributes() {
        let element = rsx! {
            Card { frame: RegionsFrame, class: "card" }
        };

        let document = dioxus_ssr::render_element(element);

        let expectation = r#"<section class="card"><p>header</p><p>body</p><p>footer</p></section>"#;
        assert_eq!(document, expectation);
    }

    #[test]
    fn a_card_of_a_frame_without_a_header_and_a_footer_shows_only_the_body() {
        let element = rsx! {
            Card { frame: BodyFrame }
        };

        let document = dioxus_ssr::render_element(element);

        assert_eq!(document, "<section><p>body</p></section>");
    }
}
