pub mod record;

use domain_driven_design_application::port::DrivenPort;
use record::QueueRecord;

pub trait QueueStore: DrivenPort {
    fn read_record(&self) -> QueueRecord;

    fn observe_record(&self) -> QueueRecord;

    fn save_record(&self, queue_record: QueueRecord);
}
