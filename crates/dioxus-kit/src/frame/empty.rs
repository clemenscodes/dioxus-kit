//! The no-op region: a [`Render`] that renders nothing, for a [`Frame`] that omits
//! its header or footer.

use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::{Layer, PresentationLayer};
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::view::View;

/// The published view contract for [`Empty`] (carries nothing).
#[derive(Clone, PartialEq, Default)]
pub struct EmptyView;

impl Layer for EmptyView {
    type Layer = PresentationLayer;
}

impl View for EmptyView {}

/// The internal model for [`Empty`] (carries nothing).
#[derive(Clone, PartialEq, Default)]
pub struct EmptyModel;

impl Layer for EmptyModel {
    type Layer = PresentationLayer;
}

impl From<&EmptyView> for EmptyModel {
    fn from(_view: &EmptyView) -> Self {
        Self
    }
}

impl Model for EmptyModel {
    type View = EmptyView;
}

/// A region that renders nothing — the default `Header`/`Footer` type of a [`Frame`]
/// that has none.
///
/// [`Frame`]: browser_kit::frame::Frame
#[derive(Clone, PartialEq, Default)]
pub struct Empty;

impl Render for Empty {
    type Model = EmptyModel;
    type Output = Element;
    fn render(&self) -> Self::Output {
        rsx! {}
    }
}
