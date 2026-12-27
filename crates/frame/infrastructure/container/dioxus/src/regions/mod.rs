use browser_application::frame::{Frame, Region};
use dioxus::prelude::{Element, Props, component, dioxus_core, dioxus_signals, rsx};

#[derive(Props, Clone, PartialEq)]
pub(crate) struct RegionsModel<FrameType: Frame<Output = Element>> {
    frame: FrameType,
}

#[component]
pub(crate) fn Regions<FrameType: Frame<Output = Element>>(
    props: RegionsModel<FrameType>,
) -> Element {
    let RegionsModel { frame } = props;
    let header = frame.maybe_header().map(|region| region.render());
    let body = frame.body().render();
    let footer = frame.maybe_footer().map(|region| region.render());
    rsx! {
        {header}
        {body}
        {footer}
    }
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use browser_application::frame::{Frame, Region};
        use dioxus::prelude::*;

        #[derive(Clone, Debug, PartialEq, Eq, Default)]
        pub(crate) struct TextRegion {
            text: String,
        }

        impl From<&str> for TextRegion {
            fn from(text: &str) -> Self {
                let text = String::from(text);
                Self { text }
            }
        }

        impl Region for TextRegion {
            type Output = Element;

            fn render(&self) -> Self::Output {
                let Self { text } = self;
                rsx! { p { "{text}" } }
            }
        }

        #[derive(Clone, Debug, PartialEq, Eq, Default)]
        pub(crate) struct BodyFrame;

        impl Frame for BodyFrame {
            type Output = Element;
            type Header = TextRegion;
            type Body = TextRegion;
            type Footer = TextRegion;

            fn body(&self) -> Self::Body {
                TextRegion::from("body")
            }
        }

        #[derive(Clone, Debug, PartialEq, Eq, Default)]
        pub(crate) struct RegionsFrame;

        impl Frame for RegionsFrame {
            type Output = Element;
            type Header = TextRegion;
            type Body = TextRegion;
            type Footer = TextRegion;

            fn body(&self) -> Self::Body {
                TextRegion::from("body")
            }

            fn maybe_header(&self) -> Option<Self::Header> {
                Some(TextRegion::from("header"))
            }

            fn maybe_footer(&self) -> Option<Self::Footer> {
                Some(TextRegion::from("footer"))
            }
        }
    }
}
