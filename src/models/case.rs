use crate::models::Trace;

// Minimal required implementation of a case.
#[derive(Debug, Clone)]
pub struct Case {
    // Currently identified by the order in the array.
    // pub case_id: u32,
    pub trace: Trace,
    // Will contain additional attributes in the future.
}
