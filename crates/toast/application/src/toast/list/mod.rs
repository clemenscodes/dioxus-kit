use crate::toast::Toast;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use std::vec;
use toast_core_queue::Queue;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ToastList {
    toasts: Vec<Toast>,
}

impl Layer for ToastList {
    type Layer = ApplicationLayer;
}

impl From<Queue> for ToastList {
    fn from(queue: Queue) -> Self {
        let toasts = queue.into_iter().map(Toast::from).collect();
        Self { toasts }
    }
}

impl IntoIterator for ToastList {
    type Item = Toast;
    type IntoIter = vec::IntoIter<Toast>;

    fn into_iter(self) -> Self::IntoIter {
        self.toasts.into_iter()
    }
}
