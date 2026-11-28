//! Alpha miner (van der Aalst).
//!
//! The book defines X_L as all pairs (A, B) of non-empty activity sets where
//! every a ∈ A is causally followed by every b ∈ B and A, B are each internally
//! in choice (#). Enumerating all pairs of subsets is O(4^n). This
//! implementation grows candidates instead: it starts from pairs ({a}, {b})
//! with a → b and extends A or B one activity at a time while the pair stays
//! valid. Validity is hereditary (every sub-pair of a valid pair is valid), so
//! every member of X_L is reached, and the result equals the book's Y_L.

mod footprint;

use std::collections::{BTreeSet, HashSet};

use thiserror::Error;

use crate::log::{EventLog, TraceIdx};
use crate::petri::{AcceptingPetriNet, Arc, Marking, PetriNet, TransitionId};
use crate::projection::{ActivityId, ProjectionError, ProjectionParams, SimpleLog};

use footprint::Footprint;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AlphaError {
    #[error("the log has no traces")]
    EmptyLog,
    #[error("trace {0:?} has no events")]
    EmptyTrace(TraceIdx),
    #[error(transparent)]
    Projection(#[from] ProjectionError),
}

/// A place candidate (A, B): every a ∈ A → every b ∈ B.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Candidate {
    inputs: BTreeSet<ActivityId>,
    outputs: BTreeSet<ActivityId>,
}

pub fn discover(log: &EventLog, params: ProjectionParams) -> Result<AcceptingPetriNet, AlphaError> {
    let simple = SimpleLog::build(log, params)?;
    if simple.variants.is_empty() {
        return Err(AlphaError::EmptyLog);
    }
    if let Some(v) = simple.variants.iter().find(|v| v.activities.is_empty()) {
        return Err(AlphaError::EmptyTrace(v.traces[0]));
    }

    let activities: Vec<ActivityId> = simple.dictionary.ids().collect();
    let footprint = Footprint::new(activities.len(), &simple.variants);

    let mut places = maximal(&candidates(&activities, &footprint));
    places.sort();

    let starts: BTreeSet<ActivityId> = simple.variants.iter().map(|v| v.activities[0]).collect();
    let ends: BTreeSet<ActivityId> = simple
        .variants
        .iter()
        .map(|v| *v.activities.last().expect("non-empty"))
        .collect();

    let mut net = PetriNet::new();
    // ActivityId i becomes TransitionId i: transitions are added in id order.
    for &a in &activities {
        net.add_transition(Some(simple.dictionary.label(a)));
    }
    let t = |a: ActivityId| TransitionId(a.0);

    let source = net.add_place(None);
    for &a in &starts {
        net.add_arc(Arc::PlaceToTransition(source, t(a)))
            .expect("ids come from this net");
    }
    for c in &places {
        let p = net.add_place(None);
        for &a in &c.inputs {
            net.add_arc(Arc::TransitionToPlace(t(a), p))
                .expect("ids come from this net");
        }
        for &b in &c.outputs {
            net.add_arc(Arc::PlaceToTransition(p, t(b)))
                .expect("ids come from this net");
        }
    }
    let sink = net.add_place(None);
    for &a in &ends {
        net.add_arc(Arc::TransitionToPlace(t(a), sink))
            .expect("ids come from this net");
    }

    Ok(AcceptingPetriNet {
        net,
        initial: Marking::single(source),
        final_: Marking::single(sink),
    })
}

/// X_L, built by growing pairs from single causal relations.
fn candidates(activities: &[ActivityId], fp: &Footprint) -> HashSet<Candidate> {
    // The book also requires a # a for every member of A and B (no self-loops).
    let self_choice = |a: ActivityId| fp.choice(a, a);

    let mut all: HashSet<Candidate> = HashSet::new();
    let mut frontier: Vec<Candidate> = Vec::new();
    for &a in activities {
        for &b in activities {
            if fp.causal(a, b) && self_choice(a) && self_choice(b) {
                let c = Candidate {
                    inputs: BTreeSet::from([a]),
                    outputs: BTreeSet::from([b]),
                };
                if all.insert(c.clone()) {
                    frontier.push(c);
                }
            }
        }
    }

    while let Some(c) = frontier.pop() {
        for &x in activities {
            if !self_choice(x) {
                continue;
            }
            // Extend A: x # every a ∈ A, and x → every b ∈ B.
            if !c.inputs.contains(&x)
                && c.inputs.iter().all(|&a| fp.choice(x, a))
                && c.outputs.iter().all(|&b| fp.causal(x, b))
            {
                let mut next = c.clone();
                next.inputs.insert(x);
                if all.insert(next.clone()) {
                    frontier.push(next);
                }
            }
            // Extend B: x # every b ∈ B, and every a ∈ A → x.
            if !c.outputs.contains(&x)
                && c.outputs.iter().all(|&b| fp.choice(x, b))
                && c.inputs.iter().all(|&a| fp.causal(a, x))
            {
                let mut next = c.clone();
                next.outputs.insert(x);
                if all.insert(next.clone()) {
                    frontier.push(next);
                }
            }
        }
    }
    all
}

/// Y_L: candidates not strictly contained in another candidate.
fn maximal(candidates: &HashSet<Candidate>) -> Vec<Candidate> {
    candidates
        .iter()
        .filter(|c| {
            !candidates.iter().any(|o| {
                o != *c && c.inputs.is_subset(&o.inputs) && c.outputs.is_subset(&o.outputs)
            })
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projection::ActivityKey;
    use crate::test_util;

    /// Place candidates, each written as ("inputs", "outputs").
    type Pairs = BTreeSet<(String, String)>;

    /// X_L and Y_L of a log.
    fn x_and_y(traces: &[(&str, usize)]) -> (Pairs, Pairs) {
        let simple = SimpleLog::build(
            &test_util::log(traces),
            ProjectionParams::new(ActivityKey::new(["concept:name"])),
        )
        .unwrap();
        let activities: Vec<ActivityId> = simple.dictionary.ids().collect();
        let fp = Footprint::new(activities.len(), &simple.variants);
        let x = candidates(&activities, &fp);
        let y = maximal(&x);

        let names = |set: &BTreeSet<ActivityId>| {
            let mut labels: Vec<String> = set.iter().map(|&a| simple.dictionary.label(a)).collect();
            labels.sort();
            labels.concat()
        };
        let pairs = |cs: Vec<Candidate>| {
            cs.iter()
                .map(|c| (names(&c.inputs), names(&c.outputs)))
                .collect()
        };
        (pairs(x.into_iter().collect()), pairs(y))
    }

    fn pairs(expected: &[(&str, &str)]) -> Pairs {
        expected
            .iter()
            .map(|&(a, b)| (a.to_string(), b.to_string()))
            .collect()
    }

    #[test]
    fn x_and_y_of_l1_match_the_book() {
        let (x, y) = x_and_y(&[("abcd", 3), ("acbd", 2), ("aed", 1)]);
        assert_eq!(
            x,
            pairs(&[
                ("a", "b"),
                ("a", "c"),
                ("a", "e"),
                ("a", "be"),
                ("a", "ce"),
                ("b", "d"),
                ("c", "d"),
                ("e", "d"),
                ("be", "d"),
                ("ce", "d"),
            ])
        );
        assert_eq!(
            y,
            pairs(&[("a", "be"), ("a", "ce"), ("be", "d"), ("ce", "d")])
        );
    }

    #[test]
    fn x_and_y_of_l5_match_the_book() {
        let (x, y) = x_and_y(&[
            ("abef", 2),
            ("abecdbf", 3),
            ("abcedbf", 2),
            ("abcdebf", 4),
            ("aebcdbf", 3),
        ]);
        assert_eq!(
            x,
            pairs(&[
                ("a", "b"),
                ("a", "e"),
                ("b", "c"),
                ("b", "f"),
                ("c", "d"),
                ("d", "b"),
                ("e", "f"),
                ("ad", "b"),
                ("b", "cf"),
            ])
        );
        assert_eq!(
            y,
            pairs(&[("a", "e"), ("c", "d"), ("e", "f"), ("ad", "b"), ("b", "cf"),])
        );
    }

    #[test]
    fn activities_with_a_self_loop_get_no_candidates() {
        let (x, _) = x_and_y(&[("ac", 1), ("abc", 1), ("abbc", 1)]);
        assert_eq!(x, pairs(&[("a", "c")]));
    }
}
