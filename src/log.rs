/// Standard event contract.
#[derive(Default, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub struct Event {
    pub activity: String,
}

/// Standard trace contract.
#[derive(Default, Eq, Hash, PartialEq)]
pub struct Trace {
    pub events: Vec<Event>,
}

/// Standard log contract.
pub struct Log {
    pub traces: Vec<Trace>,
}
