use crate::models::Event;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Trace {
    pub events: Vec<Event>,
}
