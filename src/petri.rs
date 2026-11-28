//! Labelled Petri net (P, T, F, l) with initial and final markings.
//!
//! Places and transitions have distinct id types, so an arc place → place
//! cannot be expressed. Transition labels are plain strings (or `None` for a
//! silent τ transition), so a model does not depend on any log's dictionary.

use std::collections::{BTreeMap, BTreeSet};

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlaceId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TransitionId(pub u32);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// Presentation only; algorithms never rely on it.
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition {
    /// `None` = silent transition (τ).
    pub label: Option<String>,
}

/// F ⊆ (P × T) ∪ (T × P).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Arc {
    PlaceToTransition(PlaceId, TransitionId),
    TransitionToPlace(TransitionId, PlaceId),
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PetriError {
    #[error("unknown place {0:?}")]
    UnknownPlace(PlaceId),
    #[error("unknown transition {0:?}")]
    UnknownTransition(TransitionId),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PetriNet {
    places: Vec<Place>,
    transitions: Vec<Transition>,
    arcs: BTreeSet<Arc>, // sorted and free of duplicates → deterministic output
}

impl PetriNet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_place(&mut self, name: Option<String>) -> PlaceId {
        self.places.push(Place { name });
        PlaceId(self.places.len() as u32 - 1)
    }

    pub fn add_transition(&mut self, label: Option<String>) -> TransitionId {
        self.transitions.push(Transition { label });
        TransitionId(self.transitions.len() as u32 - 1)
    }

    pub fn add_arc(&mut self, arc: Arc) -> Result<(), PetriError> {
        let (p, t) = match arc {
            Arc::PlaceToTransition(p, t) | Arc::TransitionToPlace(t, p) => (p, t),
        };
        if p.0 as usize >= self.places.len() {
            return Err(PetriError::UnknownPlace(p));
        }
        if t.0 as usize >= self.transitions.len() {
            return Err(PetriError::UnknownTransition(t));
        }
        self.arcs.insert(arc);
        Ok(())
    }

    pub fn place(&self, id: PlaceId) -> &Place {
        &self.places[id.0 as usize]
    }

    pub fn transition(&self, id: TransitionId) -> &Transition {
        &self.transitions[id.0 as usize]
    }

    pub fn places(&self) -> impl Iterator<Item = (PlaceId, &Place)> {
        self.places
            .iter()
            .enumerate()
            .map(|(i, p)| (PlaceId(i as u32), p))
    }

    pub fn transitions(&self) -> impl Iterator<Item = (TransitionId, &Transition)> {
        self.transitions
            .iter()
            .enumerate()
            .map(|(i, t)| (TransitionId(i as u32), t))
    }

    pub fn arcs(&self) -> impl Iterator<Item = &Arc> {
        self.arcs.iter()
    }

    /// •p — transitions with an arc into the place.
    pub fn preset(&self, place: PlaceId) -> impl Iterator<Item = TransitionId> + '_ {
        self.arcs.iter().filter_map(move |a| match *a {
            Arc::TransitionToPlace(t, p) if p == place => Some(t),
            _ => None,
        })
    }

    /// p• — transitions with an arc out of the place.
    pub fn postset(&self, place: PlaceId) -> impl Iterator<Item = TransitionId> + '_ {
        self.arcs.iter().filter_map(move |a| match *a {
            Arc::PlaceToTransition(p, t) if p == place => Some(t),
            _ => None,
        })
    }
}

/// Number of tokens per place; places without tokens are absent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Marking(pub BTreeMap<PlaceId, u32>);

impl Marking {
    pub fn single(place: PlaceId) -> Self {
        Self(BTreeMap::from([(place, 1)]))
    }
}

/// Petri net with initial and final markings — the form passed between
/// discovery and conformance checking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptingPetriNet {
    pub net: PetriNet,
    pub initial: Marking,
    pub final_: Marking,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_assigned_sequentially_per_kind() {
        let mut net = PetriNet::new();
        assert_eq!(net.add_place(None), PlaceId(0));
        assert_eq!(net.add_transition(Some("a".into())), TransitionId(0));
        assert_eq!(net.add_place(Some("p".into())), PlaceId(1));
        assert_eq!(net.place(PlaceId(1)).name.as_deref(), Some("p"));
        assert_eq!(net.places().count(), 2);
        assert_eq!(net.transitions().count(), 1);
    }

    #[test]
    fn arcs_must_connect_existing_nodes() {
        let mut net = PetriNet::new();
        let p = net.add_place(None);
        let t = net.add_transition(Some("a".into()));
        let (bad_p, bad_t) = (PlaceId(7), TransitionId(7));
        assert_eq!(
            net.add_arc(Arc::PlaceToTransition(bad_p, t)),
            Err(PetriError::UnknownPlace(bad_p))
        );
        assert_eq!(
            net.add_arc(Arc::TransitionToPlace(t, bad_p)),
            Err(PetriError::UnknownPlace(bad_p))
        );
        assert_eq!(
            net.add_arc(Arc::PlaceToTransition(p, bad_t)),
            Err(PetriError::UnknownTransition(bad_t))
        );
        assert_eq!(
            net.add_arc(Arc::TransitionToPlace(bad_t, p)),
            Err(PetriError::UnknownTransition(bad_t))
        );
        assert_eq!(net.arcs().count(), 0);
    }

    #[test]
    fn duplicate_arcs_are_stored_once() {
        let mut net = PetriNet::new();
        let p = net.add_place(None);
        let t = net.add_transition(None);
        net.add_arc(Arc::PlaceToTransition(p, t)).unwrap();
        net.add_arc(Arc::PlaceToTransition(p, t)).unwrap();
        assert_eq!(net.arcs().count(), 1);
    }

    #[test]
    fn preset_and_postset_of_a_place() {
        let mut net = PetriNet::new();
        let p = net.add_place(None);
        let [a, b, c] = [
            net.add_transition(Some("a".into())),
            net.add_transition(Some("b".into())),
            net.add_transition(Some("c".into())),
        ];
        net.add_arc(Arc::TransitionToPlace(a, p)).unwrap();
        net.add_arc(Arc::PlaceToTransition(p, b)).unwrap();
        net.add_arc(Arc::PlaceToTransition(p, c)).unwrap();
        assert_eq!(net.preset(p).collect::<Vec<_>>(), [a]);
        assert_eq!(net.postset(p).collect::<Vec<_>>(), [b, c]);
    }

    #[test]
    fn silent_transition_has_no_label() {
        let mut net = PetriNet::new();
        let tau = net.add_transition(None);
        assert_eq!(net.transition(tau).label, None);
    }

    #[test]
    fn single_marking_puts_one_token() {
        let marking = Marking::single(PlaceId(3));
        assert_eq!(marking.0.into_iter().collect::<Vec<_>>(), [(PlaceId(3), 1)]);
    }
}
