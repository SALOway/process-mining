use std::{collections::HashMap, error::Error, process};

mod petri;

mod activity_dictionary;
use activity_dictionary::ActivityDictionary;

mod csv_reader;
use csv_reader::get_traces;

mod log;
use log::Log;

mod alpha;
use crate::{
    alpha::discover,
    petri::{PetriArc, PetriNode},
};

mod footprint;

mod log_projection;
use log_projection::EventLogProjection;

fn main() {
    if let Err(err) = run() {
        println!("{}", err);
        process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    // NOTE: Import

    let log = Log {
        traces: get_traces(),
    };

    // NOTE: Discovery
    let activity_dict = ActivityDictionary::from_activities(&["a", "b", "c", "d", "e", "f"]);

    let log_projection = EventLogProjection::from(&log, activity_dict);

    let net = discover(&log_projection);

    // NOTE: Human-readable result interpretation
    let mut place_labels: HashMap<usize, &str> = HashMap::new();
    let mut transition_labels: HashMap<usize, &str> = HashMap::new();

    for node in &net.nodes {
        match node {
            PetriNode::Place { id, label } => {
                place_labels.insert(*id, label.as_str());
            }
            PetriNode::Transition { id, label } => {
                transition_labels.insert(*id, label.as_str());
            }
        }
    }

    let places = net.places();
    println!("--- Petri Net Constructed ---");
    println!("Total Places: {}", places.len());
    println!("Total Arcs: {}\n", net.arcs.len());

    let arcs_t_to_p = net.arcs.iter().filter_map(|arc| match arc {
        PetriArc::TransitionToPlace { transition, place } => Some((*transition, *place)),
        _ => None,
    });

    let arcs_p_to_t = net.arcs.iter().filter_map(|arc| match arc {
        PetriArc::PlaceToTransition { place, transition } => Some((*place, *transition)),
        _ => None,
    });

    println!("Arcs T -> P:");
    for (t, p) in arcs_t_to_p {
        println!("  {} -> {}", transition_labels[&t], place_labels[&p]);
    }

    println!("\nArcs P -> T:");
    for (p, t) in arcs_p_to_t {
        println!("  {} -> {}", place_labels[&p], transition_labels[&t]);
    }

    Ok(())
}
