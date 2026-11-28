//! Discover a Petri net from a CSV file with the alpha miner.
//!
//! cargo run --example alpha -- data/sample-02.csv
//!
//! The CSV is expected to have the columns `case_id`, `activity_name` and
//! `timestamp` (an integer used for ordering), like the files in `data/`.

use std::error::Error;

use process_mining::alpha::discover;
use process_mining::io::csv::{ColumnMapping, CsvImport, ValueKind};
use process_mining::petri::{AcceptingPetriNet, PlaceId};
use process_mining::projection::{ActivityKey, ProjectionParams};

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "data/sample-01.csv".to_string());

    let import = CsvImport {
        columns: vec![
            ColumnMapping::new("case_id", "case:id", ValueKind::String),
            ColumnMapping::new("activity_name", "concept:name", ValueKind::String),
            ColumnMapping::new("timestamp", "time:order", ValueKind::Int),
        ],
        case_key: vec!["case:id".into()],
        order_key: Some("time:order".into()),
    };
    let result = import.read_path(&path)?;
    for warning in &result.report.warnings {
        eprintln!("warning: {warning:?}");
    }
    println!(
        "{path}: {} traces, {} events",
        result.log.trace_count(),
        result.log.event_count()
    );

    let model = discover(
        &result.log,
        ProjectionParams::new(ActivityKey::new(["concept:name"])),
    )?;
    print_net(&model);
    Ok(())
}

fn print_net(model: &AcceptingPetriNet) {
    let net = &model.net;
    let name = |p: PlaceId| {
        if model.initial.0.contains_key(&p) {
            "start".to_string()
        } else if model.final_.0.contains_key(&p) {
            "end".to_string()
        } else {
            format!("p{}", p.0)
        }
    };
    let label = |t| {
        net.transition(t)
            .label
            .clone()
            .unwrap_or_else(|| "τ".into())
    };
    for (p, _) in net.places() {
        let inputs: Vec<String> = net.preset(p).map(label).collect();
        let outputs: Vec<String> = net.postset(p).map(label).collect();
        println!(
            "{:>5}: {{{}}} → {{{}}}",
            name(p),
            inputs.join(", "),
            outputs.join(", ")
        );
    }
}
