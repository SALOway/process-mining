use std::collections::{BTreeSet, HashSet};

use crate::{
    footprint::{Footprint, Relation},
    log_projection::{EventLogProjection, TraceProjection},
    petri::{PetriArc, PetriNet, PetriNode},
};

pub type ActivityId = usize;

/// A place candidate used for alpha miner alogrithm.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
struct PlaceCandidate {
    incoming: BTreeSet<ActivityId>,
    outgoing: BTreeSet<ActivityId>,
}

pub fn discover(log: &EventLogProjection) -> PetriNet {
    let footprint = Footprint::new(&log.activities, &log.variants);

    let place_candidates: HashSet<PlaceCandidate> =
        generate_place_candidates(&log.activities, &footprint.causal(), &footprint.conflict());

    let mut places: Vec<PlaceCandidate> = find_maximal_places(&place_candidates);

    let (initial_place, final_place) = get_initial_and_final_places(&log.variants);

    places.sort_unstable();
    places.insert(0, initial_place);
    places.push(final_place);

    let nodes = log
        .activities
        .iter()
        .map(|&id| PetriNode::Transition {
            id,
            label: log
                .activity_dictionary
                .get_name(id)
                .expect("Should be")
                .to_string(),
        })
        .chain(places.iter().enumerate().map(|(idx, _)| {
            let label = if idx == 0 {
                "start".to_string()
            } else if idx == places.len() - 1 {
                "end".to_string()
            } else {
                format!("p{}", idx)
            };
            PetriNode::Place { id: idx, label }
        }))
        .collect();

    let arcs = generate_arcs(&places);
    let arcs = arcs.iter().map(|a| *a).collect();

    PetriNet { nodes, arcs }
}

fn find_maximal_places(place_candidates: &HashSet<PlaceCandidate>) -> Vec<PlaceCandidate> {
    let mut places: Vec<PlaceCandidate> = Vec::new();

    for candidate in place_candidates {
        let mut is_maximal = true;

        for other in place_candidates {
            if other.incoming.len() >= candidate.incoming.len()
                && other.outgoing.len() >= candidate.outgoing.len()
                && candidate != other
                && candidate.incoming.is_subset(&other.incoming)
                && candidate.outgoing.is_subset(&other.outgoing)
            {
                is_maximal = false;
                break;
            }
        }

        if is_maximal {
            places.push(candidate.clone());
        }
    }

    places
}

fn generate_place_candidates(
    activities: &[ActivityId],
    causal: &HashSet<Relation>,
    conflict: &HashSet<Relation>,
) -> HashSet<PlaceCandidate> {
    let mut place_candidates: HashSet<PlaceCandidate> = get_initial_place_candidates(causal);

    let mut changed = true;
    while changed {
        changed = false;

        let new_candidates =
            generate_place_candidate_extensions(&place_candidates, activities, causal, conflict);

        for candidate in new_candidates {
            if place_candidates.insert(candidate) {
                changed = true;
            }
        }
    }

    place_candidates
}

fn get_initial_place_candidates(causal: &HashSet<Relation>) -> HashSet<PlaceCandidate> {
    let mut place_candidates = HashSet::new();

    for &(a, b) in causal {
        place_candidates.insert(PlaceCandidate {
            incoming: BTreeSet::from([a]),
            outgoing: BTreeSet::from([b]),
        });
    }

    place_candidates
}

fn get_initial_and_final_places(traces: &[TraceProjection]) -> (PlaceCandidate, PlaceCandidate) {
    let mut initial_transitions = BTreeSet::new();
    let mut final_transitions = BTreeSet::new();

    for trace in traces {
        // TODO: Check for proper error handling.
        if let Some(&activity_id) = trace.events.first() {
            initial_transitions.insert(activity_id);
        }

        if let Some(&activity_id) = trace.events.last() {
            final_transitions.insert(activity_id);
        }
    }

    let initial_place = PlaceCandidate {
        incoming: BTreeSet::new(),
        outgoing: initial_transitions,
    };
    let final_place = PlaceCandidate {
        incoming: final_transitions,
        outgoing: BTreeSet::new(),
    };

    (initial_place, final_place)
}

// NOTE: `clone()` may be very problematic for large amount of allocations
fn generate_place_candidate_extensions(
    place_candidates: &HashSet<PlaceCandidate>,
    activities: &[ActivityId],
    causal: &HashSet<Relation>,
    conflict: &HashSet<Relation>,
) -> Vec<PlaceCandidate> {
    let mut new_pairs: Vec<PlaceCandidate> = Vec::new();

    for candidate in place_candidates {
        for &activity in activities {
            // Left expansion
            if !candidate.incoming.contains(&activity)
                && is_valid_left_extension(
                    activity,
                    &candidate.incoming,
                    &candidate.outgoing,
                    causal,
                    conflict,
                )
            {
                let mut new_incoming = candidate.incoming.clone();
                new_incoming.insert(activity);

                let candidate = PlaceCandidate {
                    incoming: new_incoming,
                    outgoing: candidate.outgoing.clone(),
                };

                if !place_candidates.contains(&candidate) {
                    new_pairs.push(candidate);
                }
            }

            // Right expansion
            if !candidate.outgoing.contains(&activity)
                && is_valid_right_extension(
                    activity,
                    &candidate.incoming,
                    &candidate.outgoing,
                    causal,
                    conflict,
                )
            {
                let mut new_outgoing = candidate.outgoing.clone();
                new_outgoing.insert(activity);

                let candidate = PlaceCandidate {
                    incoming: candidate.incoming.clone(),
                    outgoing: new_outgoing,
                };

                if !place_candidates.contains(&candidate) {
                    new_pairs.push(candidate);
                }
            }
        }
    }

    new_pairs
}

fn is_valid_left_extension(
    x: ActivityId,
    a_set: &BTreeSet<ActivityId>,
    b_set: &BTreeSet<ActivityId>,
    causal: &HashSet<Relation>,
    conflict: &HashSet<Relation>,
) -> bool {
    let is_internal_conflict = a_set.iter().all(|&a| conflict.contains(&(x, a)));

    let is_connected_to_b = b_set.iter().all(|&b| causal.contains(&(x, b)));

    is_internal_conflict && is_connected_to_b
}

fn is_valid_right_extension(
    x: ActivityId,
    a_set: &BTreeSet<ActivityId>,
    b_set: &BTreeSet<ActivityId>,
    causal: &HashSet<Relation>,
    conflict: &HashSet<Relation>,
) -> bool {
    let is_internal_conflict = b_set.iter().all(|&a| conflict.contains(&(x, a)));

    let is_connected_from_a = a_set.iter().all(|&a| causal.contains(&(a, x)));

    is_internal_conflict && is_connected_from_a
}

fn generate_arcs(places: &[PlaceCandidate]) -> HashSet<PetriArc> {
    let mut arcs = HashSet::new();

    for (place_idx, place) in places.iter().enumerate() {
        for &transition in &place.incoming {
            arcs.insert(PetriArc::TransitionToPlace {
                transition,
                place: place_idx,
            });
        }

        for &transition in &place.outgoing {
            arcs.insert(PetriArc::PlaceToTransition {
                place: place_idx,
                transition,
            });
        }
    }

    arcs
}
