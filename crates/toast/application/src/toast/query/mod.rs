use crate::toast::list::ToastList;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ToastQuery;

impl Layer for ToastQuery {
    type Layer = ApplicationLayer;
}

impl Query for ToastQuery {
    type Output = ToastList;
}
