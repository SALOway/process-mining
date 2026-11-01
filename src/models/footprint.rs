use std::collections::HashSet;

pub struct Footprint {
    pub directly_follows: HashSet<(u32, u32)>,
    pub causal: HashSet<(u32, u32)>,
    pub conflict: HashSet<(u32, u32)>,
    pub parallel: HashSet<(u32, u32)>,
}
