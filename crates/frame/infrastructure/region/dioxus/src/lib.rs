use browser_application::frame::Region;
use dioxus::prelude::{Element, VNode};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct EmptyRegion;

impl Region for EmptyRegion {
    type Output = Element;

    fn render(&self) -> Self::Output {
        VNode::empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_region_renders_nothing() {
        let region = EmptyRegion;

        let element = region.render();

        assert_eq!(dioxus_ssr::render_element(element), "");
    }
}
