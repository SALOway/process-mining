//! Discover a Petri net from a CSV file with the alpha miner.
//!
//! cargo run --example alpha -- data/sample-02.csv
//!
//! The CSV is expected to have the columns `case_id`, `activity_name` and
//! `timestamp` (an integer used for ordering), like the files in `data/`.

use std::error::Error;

use stezhka::alpha::discover;
use stezhka::io::csv::{ColumnMapping, CsvImport, ValueKind};
use stezhka::petri::{AcceptingPetriNet, PlaceId};
use stezhka::projection::{ActivityKey, ProjectionParams};

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "data/sample-01.csv".to_string());

    let import = CsvImport {
        columns: vec![
            ColumnMapping::new("case_id", "trace:concept:name", ValueKind::String),
            ColumnMapping::new("activity_name", "concept:name", ValueKind::String),
            ColumnMapping::new("timestamp", "timestamp", ValueKind::Int),
        ],
        case_key: vec!["trace:concept:name".into()],
        order_key: Some("timestamp".into()),
    };
    let result = import.read_path(&path)?;
    for warning in &result.report.warnings {
        eprintln!("warning: {warning}");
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
        if model.initial_marking.0.contains_key(&p) {
            "start".to_string()
        } else if model.final_marking.0.contains_key(&p) {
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
