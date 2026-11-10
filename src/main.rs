use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

mod models;
use models::ActivityDictionary;

type ActivityLabel = str;
type ActivityId = u32;
type TraceId = u32;
type Trace = Vec<ActivityId>;
type Place = (BTreeSet<ActivityId>, BTreeSet<ActivityId>);
type Relation = (ActivityId, ActivityId);
type PlaceId = usize;
type InputArc = (ActivityId, PlaceId);
type OutputArc = (PlaceId, ActivityId);

fn main() {
    // # ETL stage
    let activity_dict = ActivityDictionary::from_activities(&["a", "b", "c", "d", "e", "f"]);

    #[rustfmt::skip]
    let raw_event_log = [
        (1, "a"), (1, "b"), (1, "c"), (1, "d"),
        (2, "a"), (2, "c"), (2, "b"), (2, "d"),
        (3, "a"), (3, "e"), (3, "d"),
        (4, "a"), (4, "b"), (4, "c"), (4, "d"),
        (5, "a"), (5, "c"), (5, "b"), (5, "d"),
        (6, "a"), (6, "b"), (6, "c"), (6, "d"),
    ];

    // #[rustfmt::skip]
    // let raw_event_log = [
    //     (1, "a"), (1, "b"), (1, "c"), (1, "d"),
    //     (2, "a"), (2, "b"), (2, "c"), (2, "d"),
    //     (3, "a"), (3, "b"), (3, "c"), (3, "d"),
    //     (4, "a"), (4, "c"), (4, "b"), (4, "d"),
    //     (5, "a"), (5, "c"), (5, "b"), (5, "d"),
    //     (6, "a"), (6, "c"), (6, "b"), (6, "d"),
    //     (7, "a"), (7, "c"), (7, "b"), (7, "d"),
    //     (8, "a"), (8, "b"), (8, "c"), (8, "e"), (8, "f"), (8, "b"), (8, "c"), (8, "d"),
    //     (9, "a"), (9, "b"), (9, "c"), (9, "e"), (9, "f"), (9, "b"), (9, "c"), (9, "d"),
    //     (10, "a"), (10, "b"), (10, "c"), (10, "e"), (10, "f"), (10, "c"), (10, "b"), (10, "d"),
    //     (11, "a"), (11, "c"), (11, "b"), (11, "e"), (11, "f"), (11, "b"), (11, "c"), (11, "d"),
    //     (12, "a"), (12, "c"), (12, "b"), (12, "e"), (12, "f"), (12, "b"), (12, "c"), (12, "d"),
    //     (13, "a"), (13, "c"), (13, "b"), (13, "e"), (13, "f"), (13, "b"), (13, "c"), (13, "e"), (13, "f"), (13, "c"), (13, "b"), (13, "d"),
    // ];

    // raw_event_log.sort.by_first_value

    let traces: Vec<Trace> = collect_traces(&raw_event_log, &activity_dict);

    // # Discovery Stage

    let variants: HashMap<&Trace, usize> = get_variants(&traces);

    let (initial_place, final_place) = get_initial_and_final_places(variants.keys());

    let activities: Vec<ActivityId> = get_sorted_activity_set(variants.keys());

    let directly_follows: HashSet<Relation> = get_directly_follows_relations(variants.keys());

    let (causal, conflict, _parallel) = classify_activity_relations(&activities, &directly_follows);

    let place_candidates: HashSet<Place> =
        generate_place_candidates(&activities, &causal, &conflict);

    let mut places: Vec<Place> = find_maximal_places(&place_candidates);

    places.push(initial_place);
    places.push(final_place);
    places.sort_unstable();

    let (arcs_t_to_p, arcs_p_to_t) = generate_arcs(places.iter());

    // Human-readable result interpretation
    println!("--- Petri Net Constructed ---");
    println!("Total Places: {}", places.len());
    println!("Total Arcs: {}\n", arcs_t_to_p.len() + arcs_p_to_t.len());

    let mut place_labels: Vec<String> = Vec::with_capacity(places.len());
    let mut p_counter = 1;

    for (inputs, outputs) in &places {
        if inputs.is_empty() {
            place_labels.push("start".to_string());
        } else if outputs.is_empty() {
            place_labels.push("end".to_string());
        } else {
            place_labels.push(format!("p{}", p_counter));
            p_counter += 1;
        }
    }

    let place_label = |idx: usize| -> &str { &place_labels[idx] };

    println!("Arcs T -> P:");
    for &(t, p) in &arcs_t_to_p {
        println!(
            "  {} -> {}",
            activity_dict.get_name(t).unwrap(),
            place_label(p)
        );
    }

    println!("\nArcs P -> T:");
    for &(p, t) in &arcs_p_to_t {
        println!(
            "  {} -> {}",
            place_label(p),
            activity_dict.get_name(t).unwrap()
        );
    }
}

fn generate_arcs<'a>(
    places: impl Iterator<Item = &'a Place>,
) -> (BTreeSet<InputArc>, BTreeSet<OutputArc>) {
    let mut arcs_t_to_p = BTreeSet::new();
    let mut arcs_p_to_t = BTreeSet::new();

    for (place_idx, (inputs, outputs)) in places.enumerate() {
        for &transition in inputs {
            arcs_t_to_p.insert((transition, place_idx));
        }

        for &transition in outputs {
            arcs_p_to_t.insert((place_idx, transition));
        }
    }

    (arcs_t_to_p, arcs_p_to_t)
}

fn get_initial_and_final_places<T>(traces: impl Iterator<Item = T>) -> (Place, Place)
where
    T: AsRef<[ActivityId]>,
{
    let (initial_transitions, final_transitions) = get_initial_and_final_transitions(traces);

    let initial_place = (BTreeSet::new(), initial_transitions);
    let final_place = (final_transitions, BTreeSet::new());

    (initial_place, final_place)
}

fn get_initial_and_final_transitions<T>(
    traces: impl Iterator<Item = T>,
) -> (BTreeSet<ActivityId>, BTreeSet<ActivityId>)
where
    T: AsRef<[ActivityId]>,
{
    let mut initial_transitions = BTreeSet::new();
    let mut final_transitions = BTreeSet::new();

    for trace in traces {
        let trace = trace.as_ref();

        if let Some(&first) = trace.first() {
            initial_transitions.insert(first);
        }

        if let Some(&last) = trace.last() {
            final_transitions.insert(last);
        }
    }

    (initial_transitions, final_transitions)
}

fn find_maximal_places(place_candidates: &HashSet<Place>) -> Vec<Place> {
    let mut places: Vec<Place> = Vec::new();

    for candidate in place_candidates {
        let (a, b) = candidate;
        let mut is_maximal = true;

        for other in place_candidates {
            let (other_a, other_b) = other;

            if other_a.len() >= a.len()
                && other_b.len() >= b.len()
                && candidate != other
                && a.is_subset(other_a)
                && b.is_subset(other_b)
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
) -> HashSet<Place> {
    let mut place_candidates: HashSet<Place> = get_initial_place_candidates(causal);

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

fn get_initial_place_candidates(causal: &HashSet<Relation>) -> HashSet<Place> {
    let mut place_candidates: HashSet<Place> = HashSet::new();

    for &(a, b) in causal {
        place_candidates.insert(([a].into(), [b].into()));
    }

    place_candidates
}

// NOTE: `clone()` may be very problematic for large amount of allocations
fn generate_place_candidate_extensions(
    place_candidates: &HashSet<Place>,
    activities: &[ActivityId],
    causal: &HashSet<Relation>,
    conflict: &HashSet<Relation>,
) -> Vec<Place> {
    let mut new_pairs: Vec<Place> = Vec::new();

    for (a_set, b_set) in place_candidates {
        for &activity in activities {
            // Left expansion
            if !a_set.contains(&activity)
                && is_valid_left_extension(activity, a_set, b_set, causal, conflict)
            {
                let mut new_a = a_set.clone();
                new_a.insert(activity);

                let candidate = (new_a, b_set.clone());

                if !place_candidates.contains(&candidate) {
                    new_pairs.push(candidate);
                }
            }

            // Right expansion
            if !b_set.contains(&activity)
                && is_valid_right_extension(activity, a_set, b_set, causal, conflict)
            {
                let mut new_b = b_set.clone();
                new_b.insert(activity);

                let candidate = (a_set.clone(), new_b);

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

// NOTE: Alternatively, something about footprint matrix, e.g., adjacency matrix.
fn classify_activity_relations(
    activities: &[ActivityId],
    directly_follows: &HashSet<Relation>,
) -> (HashSet<Relation>, HashSet<Relation>, HashSet<Relation>) {
    let mut causal: HashSet<Relation> = HashSet::new();
    // Both might be transformed into boolean index matricies,
    // but will require strict indicies control.
    let mut conflict: HashSet<Relation> = HashSet::new();
    let mut parallel: HashSet<Relation> = HashSet::new();

    let n = activities.len();

    for i in 0..n {
        for j in i..n {
            let x = activities[i];
            let y = activities[j];

            let x_follows_y = directly_follows.contains(&(x, y));
            let y_follows_x = directly_follows.contains(&(y, x));

            match (x_follows_y, y_follows_x) {
                (true, false) => {
                    causal.insert((x, y));
                }
                (false, true) => {
                    causal.insert((y, x));
                }
                (true, true) => {
                    parallel.insert((x, y));
                    parallel.insert((y, x));
                }
                (false, false) => {
                    conflict.insert((x, y));
                    conflict.insert((y, x));
                }
            }
        }
    }

    (causal, conflict, parallel)
}

fn get_directly_follows_relations<'a, T>(traces: impl Iterator<Item = T>) -> HashSet<Relation>
where
    T: AsRef<[ActivityId]>,
{
    let mut directly_follows: HashSet<Relation> = HashSet::new();
    for trace in traces {
        directly_follows.extend(
            trace
                .as_ref()
                .windows(2)
                .map(|act_ids| (act_ids[0], act_ids[1])),
        );
    }
    directly_follows
}

fn get_sorted_activity_set<'a, T>(traces: impl Iterator<Item = T>) -> Vec<ActivityId>
where
    T: AsRef<[ActivityId]>,
{
    let mut activities: Vec<ActivityId> = Vec::new();

    for trace in traces {
        activities.extend_from_slice(trace.as_ref());
    }

    activities.sort_unstable();
    activities.dedup();

    activities
}

fn get_variants(traces: &[Trace]) -> HashMap<&Trace, usize> {
    let mut variants: HashMap<&Trace, usize> = HashMap::new();
    for trace in traces {
        *variants.entry(&trace).or_default() += 1;
    }
    variants
}

fn collect_traces(
    raw_event_log: &[(TraceId, &str)],
    activity_dict: &ActivityDictionary,
) -> Vec<Trace> {
    let mut grouped_traces: BTreeMap<u32, Trace> = BTreeMap::new();
    for &(trace_id, activity_label) in raw_event_log {
        let Some(activity_id) = activity_dict.get_id(activity_label) else {
            continue;
        };
        grouped_traces
            .entry(trace_id)
            .or_default()
            .push(activity_id);
    }
    grouped_traces
        .into_iter()
        .map(|(_k, trace)| trace)
        .collect()
}
