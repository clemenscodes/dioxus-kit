use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Status {
    Success,
    Error,
    Warning,
    Information,
}

impl Layer for Status {
    type Layer = DomainLayer;
}

impl ValueObject for Status {}
