pub type PlaceId = usize;
pub type TransitionId = usize;

/// A Petri-net abstraction that describes a state of the net.
#[derive(Debug, Clone)]
pub enum PetriNode {
    Place { id: PlaceId, label: String },
    Transition { id: TransitionId, label: String },
}

/// A directed connection between nodes (places and transitions) in the Petri-net.
#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
pub enum PetriArc {
    TransitionToPlace {
        transition: TransitionId,
        place: PlaceId,
    },
    PlaceToTransition {
        place: PlaceId,
        transition: TransitionId,
    },
}

/// A Petri-net itself.
pub struct PetriNet {
    pub nodes: Vec<PetriNode>,
    pub arcs: Vec<PetriArc>,
}

impl PetriNet {
    pub fn places(&self) -> Vec<&PetriNode> {
        self.nodes
            .iter()
            .filter(|n| matches!(n, PetriNode::Place { .. }))
            .collect()
    }

    pub fn transitions(&self) -> Vec<&PetriNode> {
        self.nodes
            .iter()
            .filter(|n| matches!(n, PetriNode::Transition { .. }))
            .collect()
    }
}
