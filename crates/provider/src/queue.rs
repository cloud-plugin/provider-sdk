use std::{future::Future, pin::Pin};
use wire::queue::QueueMessage;

pub type Publish<'a> = Pin<Box<dyn Future<Output = anyhow::Result<()>> + Send + 'a>>;

/// One configured queue. Publishing returns success only on durable broker
/// confirmation. An uncertain outcome is retried using the same message ID.
pub trait Queue: Send {
    fn publish<'a>(&'a mut self, message: &'a QueueMessage) -> Publish<'a>;
}
