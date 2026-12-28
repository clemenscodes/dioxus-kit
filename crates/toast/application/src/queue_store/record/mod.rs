use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use toast_core_queue::Queue;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct QueueRecord {
    queue: Queue,
}

impl Layer for QueueRecord {
    type Layer = ApplicationLayer;
}

impl From<Queue> for QueueRecord {
    fn from(queue: Queue) -> Self {
        Self { queue }
    }
}

impl From<QueueRecord> for Queue {
    fn from(queue_record: QueueRecord) -> Self {
        let QueueRecord { queue } = queue_record;
        queue
    }
}
