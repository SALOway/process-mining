//! Petri nets: models of which steps of a process may follow which.
//!
//! A process model says, at each point of a case, which steps may come next. For
//! example: an order is accepted; then it is paid and shipped, in either order;
//! when both are done, it is closed. A Petri net expresses such rules with
//! *transitions*, which are the steps, and *places*, which are the conditions
//! between steps, connected by *arcs*. While a case runs, places hold *tokens*
//! that show which conditions currently hold.
//!
//! The net for the order example, with places in parentheses:
//!
//! ```text
//!             ┌──► (p1) ──► Pay ───► (p3) ──┐
//! (start) ──► Accept                        ├──► Close ──► (end)
//!             └──► (p2) ──► Ship ──► (p4) ──┘
//! ```
//!
//! A case starts with one token in `start`. A transition can *fire* when each of
//! its input places holds a token; firing takes one token from each input place and
//! puts one into each output place. So `Accept` fires first and puts a token into
//! `p1` and one into `p2`. Now `Pay` and `Ship` can both fire, in either order.
//! `Close` needs tokens in both `p3` and `p4`, so it waits for both. Once `Close`
//! has fired, the only token is in `end`, and the case is complete.
//!
//! The same rule expresses the other basic patterns: a place with two output
//! transitions is a choice, because whichever transition fires first takes the
//! token; a path that leads back to an earlier place is a loop.
//!
//! The types of this module:
//!
//! - [`PetriNet`]: the structure, places and transitions connected by arcs;
//! - [`Marking`]: where the tokens are, which is the state of a case;
//! - [`AcceptingPetriNet`]: a net with the marking a case starts in and the marking
//!   it ends in. Discovery returns its models in this form.
//!
//! The formal definitions are in Section 3.2 of W. M. P. van der Aalst, *Process
//! Mining: Data Science in Action*, 2nd ed., 2016. The repository has a longer
//! introduction in `docs/theory/petri-nets.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use thiserror::Error;

/// The identifier of a place in a [`PetriNet`].
///
/// Places are numbered from 0 in the order they were added. An id is
/// meaningful only for the net it came from.
///
/// [`Display`](fmt::Display) writes the number, such as `3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlaceId(pub usize);

impl fmt::Display for PlaceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// The identifier of a transition in a [`PetriNet`].
///
/// Transitions are numbered from 0 in the order they were added. An id is
/// meaningful only for the net it came from.
///
/// [`Display`](fmt::Display) writes the number, such as `3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TransitionId(pub usize);

impl fmt::Display for TransitionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A place of a Petri net: a condition between steps of the process, such as "the
/// order is accepted and waits for payment".
///
/// While a case runs, a place holds a token when its condition holds; see
/// [`Marking`]. The transitions with an arc into a place produce its condition, the
/// transitions with an arc out of it need the condition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// The name of the place, such as `start`, or `None` for an unnamed place.
    ///
    /// Names are meant for display. They are not unique, and no algorithm reads
    /// them.
    pub name: Option<String>,
}

/// A transition of a Petri net: a step of the process, such as "Pay".
///
/// A transition fires when each of its input places holds a token. In a model
/// discovered from a log, each transition stands for an activity of the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition {
    /// The activity the transition stands for, or `None` for a silent transition
    /// (τ), which leaves no event in a log.
    pub label: Option<String>,
}

/// An arc of a Petri net, which always connects a place with a transition.
///
/// An arc between two places or between two transitions cannot be expressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Arc {
    /// An arc from a place to a transition: the place is an input of the
    /// transition.
    PlaceToTransition(PlaceId, TransitionId),
    /// An arc from a transition to a place: the place is an output of the
    /// transition.
    TransitionToPlace(TransitionId, PlaceId),
}

/// The error returned when an arc refers to a node that the net does not have.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PetriError {
    /// The net has no place with this id.
    #[error("the net has no place {0}")]
    UnknownPlace(PlaceId),
    /// The net has no transition with this id.
    #[error("the net has no transition {0}")]
    UnknownTransition(TransitionId),
}

/// A Petri net: a model of a process, made of places, transitions and the arcs
/// between them.
///
/// - A [`Transition`] is a step of the process. Its label names the activity it
///   stands for; a transition without a label is a silent step that leaves no
///   event in a log.
/// - A [`Place`] is a condition between steps, such as "the order is accepted and
///   waits for payment".
/// - An [`Arc`] connects a place with a transition. The places with an arc into a
///   transition are its *inputs*: the conditions the step needs. The places it has
///   an arc to are its *outputs*: the conditions the step brings about.
///
/// A transition can fire when each of its input places holds a token; firing takes
/// one token from each input and puts one into each output. The
/// [module documentation](crate::petri) shows with an example how this rule
/// expresses sequence, parallel steps, choice and loops.
///
/// `PetriNet` holds the structure only. The tokens of a running case are a
/// [`Marking`], and an [`AcceptingPetriNet`] adds the markings in which a case
/// starts and ends. Places and transitions are added one at a time and are named
/// by the ids the net returns.
///
/// In the book this is the labelled Petri net (P, T, F, A, l) of Definition 3.4.
///
/// # Examples
///
/// ```
/// use stezhka::petri::{Arc, PetriNet};
///
/// // start → Accept → end
/// let mut net = PetriNet::new();
/// let start = net.add_place(Some("start".into()));
/// let accept = net.add_transition(Some("Accept".into()));
/// let end = net.add_place(Some("end".into()));
/// net.add_arc(Arc::PlaceToTransition(start, accept))?;
/// net.add_arc(Arc::TransitionToPlace(accept, end))?;
///
/// assert_eq!(net.postset(start).collect::<Vec<_>>(), [accept]);
/// assert_eq!(net.preset(end).collect::<Vec<_>>(), [accept]);
/// # Ok::<(), stezhka::petri::PetriError>(())
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PetriNet {
    places: Vec<Place>,
    transitions: Vec<Transition>,
    arcs: BTreeSet<Arc>, // sorted and free of duplicates → deterministic output
}

impl PetriNet {
    /// Creates an empty net.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a place with the given name and returns its id.
    pub fn add_place(&mut self, name: Option<String>) -> PlaceId {
        self.places.push(Place { name });
        PlaceId(self.places.len() - 1)
    }

    /// Adds a transition with the given label and returns its id. A label of
    /// `None` makes the transition silent.
    pub fn add_transition(&mut self, label: Option<String>) -> TransitionId {
        self.transitions.push(Transition { label });
        TransitionId(self.transitions.len() - 1)
    }

    /// Adds an arc. Adding an arc the net already has changes nothing.
    ///
    /// # Errors
    ///
    /// Returns [`PetriError::UnknownPlace`] or [`PetriError::UnknownTransition`]
    /// if an end of the arc is not a node of this net.
    pub fn add_arc(&mut self, arc: Arc) -> Result<(), PetriError> {
        let (p, t) = match arc {
            Arc::PlaceToTransition(p, t) | Arc::TransitionToPlace(t, p) => (p, t),
        };
        if p.0 >= self.places.len() {
            return Err(PetriError::UnknownPlace(p));
        }
        if t.0 >= self.transitions.len() {
            return Err(PetriError::UnknownTransition(t));
        }
        self.arcs.insert(arc);
        Ok(())
    }

    /// Returns the place with the given id.
    ///
    /// # Panics
    ///
    /// Panics if the net has no place with this id.
    pub fn place(&self, id: PlaceId) -> &Place {
        &self.places[id.0]
    }

    /// Returns the transition with the given id.
    ///
    /// # Panics
    ///
    /// Panics if the net has no transition with this id.
    pub fn transition(&self, id: TransitionId) -> &Transition {
        &self.transitions[id.0]
    }

    /// Returns an iterator over the places and their ids, in the order they were
    /// added.
    pub fn places(&self) -> impl Iterator<Item = (PlaceId, &Place)> {
        self.places.iter().enumerate().map(|(i, p)| (PlaceId(i), p))
    }

    /// Returns an iterator over the transitions and their ids, in the order they
    /// were added.
    pub fn transitions(&self) -> impl Iterator<Item = (TransitionId, &Transition)> {
        self.transitions
            .iter()
            .enumerate()
            .map(|(i, t)| (TransitionId(i), t))
    }

    /// Returns an iterator over the arcs, in sorted order.
    pub fn arcs(&self) -> impl Iterator<Item = &Arc> {
        self.arcs.iter()
    }

    /// Returns the input transitions of a place, written •p: those with an arc
    /// into the place.
    pub fn preset(&self, place: PlaceId) -> impl Iterator<Item = TransitionId> + '_ {
        self.arcs.iter().filter_map(move |a| match *a {
            Arc::TransitionToPlace(t, p) if p == place => Some(t),
            _ => None,
        })
    }

    /// Returns the output transitions of a place, written p•: those with an arc
    /// out of the place.
    pub fn postset(&self, place: PlaceId) -> impl Iterator<Item = TransitionId> + '_ {
        self.arcs.iter().filter_map(move |a| match *a {
            Arc::PlaceToTransition(p, t) if p == place => Some(t),
            _ => None,
        })
    }
}

/// A marking: how many tokens each place of a net holds, which is the state of a
/// running case.
///
/// A token in a place means that the condition of the place holds. Each step of the
/// case, the firing of a transition, takes a token from each input place of the
/// transition and puts one into each of its output places, so the marking changes
/// with every step. A place can hold more than one token. Places without tokens are
/// not in the map.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Marking(pub BTreeMap<PlaceId, usize>);

impl Marking {
    /// Returns the marking with one token in `place` and none elsewhere.
    pub fn single(place: PlaceId) -> Self {
        Self(BTreeMap::from([(place, 1)]))
    }
}

/// A Petri net together with the marking in which a case starts and the marking in
/// which it ends.
///
/// A case starts with the tokens of the initial marking. It is complete when the
/// transitions it fired have moved the tokens to exactly the final marking. In a
/// model discovered by the alpha miner, each of the two markings is one token: in a
/// source place before the first step, and in a sink place after the last.
///
/// Discovery returns its model in this form. Conformance checking, which replays a
/// log on a model to see how well the two fit, will take it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptingPetriNet {
    /// The places, transitions and arcs of the model.
    pub net: PetriNet,
    /// The marking a case starts in, usually one token in the source place.
    pub initial_marking: Marking,
    /// The marking a complete case ends in, usually one token in the sink place.
    pub final_marking: Marking,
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
        assert_eq!(
            PetriError::UnknownPlace(bad_p).to_string(),
            "the net has no place 7"
        );
        assert_eq!(
            PetriError::UnknownTransition(bad_t).to_string(),
            "the net has no transition 7"
        );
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
