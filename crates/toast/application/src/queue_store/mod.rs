use domain_driven_design_core::port::DrivenPort;
use toast_core_queue::Queue;

pub trait QueueStore: DrivenPort {
    fn read_queue(&self) -> Queue;

    fn observe_queue(&self) -> Queue;

    fn save_queue(&self, queue: Queue);
}
