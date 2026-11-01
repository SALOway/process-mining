use crate::models::Event;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Trace {
    pub events: Vec<Event>,
}

impl Trace {
    pub fn directly_follows(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.events
            .windows(2)
            .map(|w| (w[0].activity_id, w[1].activity_id))
    }
}