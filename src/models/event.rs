// Minimal required implementation of an event. Order is defined by control-structures of higher level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Event {
    pub activity_id: u32,
    // Will contain additional attributes in the future.
}
