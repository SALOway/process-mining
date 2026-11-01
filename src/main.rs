use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

mod models;
use models::{ActivityDictionary, Case, Event, EventLog, Trace};

fn main() {
    // # ETL stage
    let activity_dict = ActivityDictionary::from_activities(&["a", "b", "c", "d", "e", "f"]);

    // #[rustfmt::skip]
    // let raw_event_log = [
    //     (1, "a"), (1, "b"), (1, "c"), (1, "d"),
    //     (2, "a"), (2, "c"), (2, "b"), (2, "d"),
    //     (3, "a"), (3, "e"), (3, "d"),
    //     (4, "a"), (4, "b"), (4, "c"), (4, "d"),
    //     (5, "a"), (5, "c"), (5, "b"), (5, "d"),
    //     (6, "a"), (6, "b"), (6, "c"), (6, "d"),
    // ];

    #[rustfmt::skip]
    let raw_event_log = [
        (1, "a"), (1, "b"), (1, "c"), (1, "d"),
        (2, "a"), (2, "b"), (2, "c"), (2, "d"),
        (3, "a"), (3, "b"), (3, "c"), (3, "d"),
        (4, "a"), (4, "c"), (4, "b"), (4, "d"),
        (5, "a"), (5, "c"), (5, "b"), (5, "d"),
        (6, "a"), (6, "c"), (6, "b"), (6, "d"),
        (7, "a"), (7, "c"), (7, "b"), (7, "d"),
        (8, "a"), (8, "b"), (8, "c"), (8, "e"), (8, "f"), (8, "b"), (8, "c"), (8, "d"),
        (9, "a"), (9, "b"), (9, "c"), (9, "e"), (9, "f"), (9, "b"), (9, "c"), (9, "d"),
        (10, "a"), (10, "b"), (10, "c"), (10, "e"), (10, "f"), (10, "c"), (10, "b"), (10, "d"),
        (11, "a"), (11, "c"), (11, "b"), (11, "e"), (11, "f"), (11, "b"), (11, "c"), (11, "d"),
        (12, "a"), (12, "c"), (12, "b"), (12, "e"), (12, "f"), (12, "b"), (12, "c"), (12, "d"),
        (13, "a"), (13, "c"), (13, "b"), (13, "e"), (13, "f"), (13, "b"), (13, "c"), (13, "e"), (13, "f"), (13, "c"), (13, "b"), (13, "d"), 
    ];

    // raw_event_log.sort.by_first_value

    // [(id, activity), (id, activity), ...] -> { id: trace[activity, activity, ...], id: trace[activity, activity, ...], ... }
    let mut grouped_cases: BTreeMap<u32, Trace> = BTreeMap::new();
    for &(case_id, activity_label) in &raw_event_log {
        let Some(activity_id) = activity_dict.get_id(activity_label) else {
            continue;
        };
        let event = Event { activity_id };
        grouped_cases.entry(case_id).or_default().events.push(event);
    }

    // { id: trace[activity, activity, ...], id: trace[activity, activity, ...], ... } -> [case, case, ...]
    let mut event_log = EventLog::default();
    for (_case_id, trace) in grouped_cases {
        event_log.cases.push(Case { trace });
    }

    // # Discovery Stage

    // [case, case, ...] -> { trace[activity, activity, ...], trace[activity, activity, ...], ... }
    let mut variants: HashMap<&Trace, usize> = HashMap::new();
    for case in &event_log.cases {
        *variants.entry(&case.trace).or_default() += 1;
    }

    // { trace[activity, activity, ...], trace[activity, activity, ...], ... } -> [ activity, activity, ... ]
    let mut activities: Vec<u32> = Vec::new();
    for (trace, _count) in variants.iter() {
        activities.extend(trace.events.iter().map(|e| e.activity_id));
    }
    activities.sort_unstable();
    activities.dedup();

    // { trace[activity, activity, ...], trace[activity, activity, ...], ... } -> { (activity, activity), (activity, activity), ... }
    let mut directly_follows = HashSet::new();
    for (trace, _count) in variants.iter() {
        directly_follows.extend(
            trace
                .events
                .windows(2)
                .map(|w| (w[0].activity_id, w[1].activity_id)),
        );
    }

    let mut causal: HashSet<(u32, u32)> = HashSet::new();
    // Both might be transformed into boolean index matricies,
    // but will require strict indicies control.
    let mut conflict: HashSet<(u32, u32)> = HashSet::new();
    let mut parallel: HashSet<(u32, u32)> = HashSet::new();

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

    let mut x_l: HashSet<(BTreeSet<u32>, BTreeSet<u32>)> = HashSet::new();
    for &(a, b) in &causal {
        let mut a_set = BTreeSet::new();
        a_set.insert(a);
        let mut b_set = BTreeSet::new();
        b_set.insert(b);
        x_l.insert((a_set, b_set));
    }

    let mut changed = true;
    while changed {
        changed = false;
        let mut new_pairs = Vec::new();

        for (a_set, b_set) in &x_l {
            for &x in &activities {
                if !a_set.contains(&x) {
                    let is_internal_conflict = a_set.iter().all(|&a| conflict.contains(&(x, a)));
                    let is_connected_to_b = b_set.iter().all(|&b| causal.contains(&(x, b)));

                    if is_internal_conflict && is_connected_to_b {
                        let mut new_a = a_set.clone();
                        new_a.insert(x);
                        let candidate = (new_a, b_set.clone());
                        if !x_l.contains(&candidate) {
                            new_pairs.push(candidate);
                        }
                    }
                }
            }

            for &y in &activities {
                if !b_set.contains(&y) {
                    let is_internal_conflict = b_set.iter().all(|&b| conflict.contains(&(y, b)));
                    let is_connected_from_a = a_set.iter().all(|&a| causal.contains(&(a, y)));

                    if is_internal_conflict && is_connected_from_a {
                        let mut new_b = b_set.clone();
                        new_b.insert(y);
                        let candidate = (a_set.clone(), new_b);
                        if !x_l.contains(&candidate) {
                            new_pairs.push(candidate);
                        }
                    }
                }
            }
        }

        for pair in new_pairs {
            if x_l.insert(pair) {
                changed = true;
            }
        }
    }

    let mut y_l: Vec<(BTreeSet<u32>, BTreeSet<u32>)> = Vec::new();
    for candidate in &x_l {
        let (a, b) = candidate;
        let mut is_maximal = true;

        for other in &x_l {
            let (other_a, other_b) = other;
            if other_a.len() >= a.len() && other_b.len() >= b.len() && candidate != other {
                if a.is_subset(other_a) && b.is_subset(other_b) {
                    is_maximal = false;
                    break;
                }
            }
        }

        if is_maximal {
            y_l.push(candidate.clone());
        }
    }

    println!("Found places Y_L: {}", y_l.len());
    for (a_set, b_set) in &y_l {
        let a_names: Vec<&str> = a_set
            .iter()
            .map(|&id| activity_dict.get_name(id).unwrap())
            .collect();
        let b_names: Vec<&str> = b_set
            .iter()
            .map(|&id| activity_dict.get_name(id).unwrap())
            .collect();
        println!("Place: ({:?}, {:?})", a_names, b_names);
    }

    let mut t_i: BTreeSet<u32> = BTreeSet::new();
    let mut t_o: BTreeSet<u32> = BTreeSet::new();
    for (trace, _count) in &variants {
        if let Some(first) = trace.events.first() {
            t_i.insert(first.activity_id);
        }
        if let Some(last) = trace.events.last() {
            t_o.insert(last.activity_id);
        }
    }

    let mut all_places: Vec<(BTreeSet<u32>, BTreeSet<u32>)> = Vec::new();
    all_places.push((BTreeSet::new(), t_i));
    all_places.push((t_o, BTreeSet::new()));
    all_places.extend(y_l);
    all_places.sort_unstable();

    println!("{all_places:?}");

    let mut arcs_t_to_p: Vec<(u32, usize)> = Vec::new(); // (transition, place)
    let mut arcs_p_to_t: Vec<(usize, u32)> = Vec::new(); // (place, transition)

    for (place_idx, (inputs, outputs)) in all_places.iter().enumerate() {
        for &t_in in inputs {
            arcs_t_to_p.push((t_in, place_idx));
        }
        for &t_out in outputs {
            arcs_p_to_t.push((place_idx, t_out));
        }
    }

    println!("--- Petri Net Constructed ---");
    println!("Total Places: {}", all_places.len());
    println!("Total Arcs: {}\n", arcs_t_to_p.len() + arcs_p_to_t.len());

    let mut place_labels: Vec<String> = Vec::with_capacity(all_places.len());
    let mut p_counter = 1;

    for (inputs, outputs) in &all_places {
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
