//! End-to-end tests of the alpha miner against the example logs of
//! W. M. P. van der Aalst, "Process Mining: Data Science in Action" (2nd ed.),
//! Section 6.2. L1 and L2 are read from `data/*.csv` through the CSV import;
//! the other logs are built in memory.
//!
//! Besides the nets the book calls correct (N1–N5), the tests pin down the
//! documented limitations of the basic algorithm: implicit places (L6),
//! short loops (L7, L8) and non-local dependencies (L9).

use stezhka::alpha::{AlphaError, discover};
use stezhka::io::ImportResult;
use stezhka::io::csv::{ColumnMapping, CsvImport, ValueKind};
use stezhka::log::{AttributeValue, EventLog, EventLogBuilder, TraceIdx};
use stezhka::petri::AcceptingPetriNet;
use stezhka::projection::{ActivityKey, ProjectionError, ProjectionParams, SimpleLog};

// ---------------------------------------------------------------- helpers ---

fn csv_import() -> CsvImport {
    CsvImport {
        columns: vec![
            ColumnMapping::new("case_id", "trace:concept:name", ValueKind::String),
            ColumnMapping::new("activity_name", "concept:name", ValueKind::String),
            ColumnMapping::new("timestamp", "timestamp", ValueKind::Int),
        ],
        case_key: vec!["trace:concept:name".into()],
        order_key: Some("timestamp".into()),
    }
}

fn data_file(name: &str) -> String {
    format!("{}/data/{name}", env!("CARGO_MANIFEST_DIR"))
}

fn import(name: &str) -> ImportResult {
    csv_import().read_path(data_file(name)).unwrap()
}

/// A log written the way the book writes it: `("abcd", 3)` is ⟨a, b, c, d⟩³.
fn book(traces: &[(&str, usize)]) -> EventLog {
    let mut builder = EventLogBuilder::default();
    for &(trace, multiplicity) in traces {
        for _ in 0..multiplicity {
            builder.begin_trace(vec![]).unwrap();
            for activity in trace.chars() {
                builder
                    .push_event(vec![(
                        "concept:name".into(),
                        AttributeValue::String(activity.to_string()),
                    )])
                    .unwrap();
            }
            builder.end_trace().unwrap();
        }
    }
    builder.build().unwrap()
}

fn params() -> ProjectionParams {
    ProjectionParams::new(ActivityKey::new(["concept:name"]))
}

/// A place described by the labels of its input and output transitions,
/// each written as one string of sorted single-character labels.
type Place = (String, String);

fn place(inputs: &str, outputs: &str) -> Place {
    (inputs.to_string(), outputs.to_string())
}

fn joined(labels: impl Iterator<Item = String>) -> String {
    let mut labels: Vec<String> = labels.collect();
    labels.sort();
    labels.concat()
}

/// Checks the whole shape of a discovered net, independently of internal ids:
/// the multiset of places, the transitions without any arc, the number of
/// arcs, and that the markings sit on the source and sink places.
fn assert_net(model: &AcceptingPetriNet, places: &[Place], isolated: &str, arcs: usize) {
    let net = &model.net;
    let label = |t| net.transition(t).label.clone().unwrap();

    let mut actual: Vec<Place> = net
        .places()
        .map(|(p, _)| {
            (
                joined(net.preset(p).map(label)),
                joined(net.postset(p).map(label)),
            )
        })
        .collect();
    actual.sort();
    let mut expected = places.to_vec();
    expected.sort();
    assert_eq!(actual, expected, "places");

    let unconnected = joined(net.transitions().map(|(t, _)| t).filter_map(|t| {
        let connected = net
            .places()
            .any(|(p, _)| net.preset(p).any(|x| x == t) || net.postset(p).any(|x| x == t));
        (!connected).then(|| label(t))
    }));
    assert_eq!(unconnected, isolated, "isolated transitions");
    assert_eq!(net.arcs().count(), arcs, "arcs");

    let (&source, &tokens) = model.initial_marking.0.iter().next().unwrap();
    assert_eq!((model.initial_marking.0.len(), tokens), (1, 1));
    assert_eq!(net.preset(source).count(), 0, "source has no input");
    let (&sink, &tokens) = model.final_marking.0.iter().next().unwrap();
    assert_eq!((model.final_marking.0.len(), tokens), (1, 1));
    assert_eq!(net.postset(sink).count(), 0, "sink has no output");
}

// ------------------------------------------- nets the book calls correct ---

#[test]
fn l1_projection_matches_the_book() {
    let result = import("sample-01.csv");
    assert!(result.orphans.is_empty());
    let simple = SimpleLog::build(&result.log, params()).unwrap();
    let variants: Vec<(String, usize)> = simple
        .variants
        .iter()
        .map(|v| (simple.labels(v).concat(), v.multiplicity()))
        .collect();
    let expected = [("abcd", 3), ("acbd", 2), ("aed", 1)].map(|(s, n)| (s.to_string(), n));
    assert_eq!(variants, expected);
}

#[test]
fn l1_gives_n1() {
    let model = discover(&import("sample-01.csv").log, params()).unwrap();
    assert_net(
        &model,
        &[
            place("", "a"),
            place("a", "be"),
            place("a", "ce"),
            place("be", "d"),
            place("ce", "d"),
            place("d", ""),
        ],
        "",
        14,
    );
}

#[test]
fn l2_gives_n2() {
    let model = discover(&import("sample-02.csv").log, params()).unwrap();
    assert_net(
        &model,
        &[
            place("", "a"),
            place("af", "b"),
            place("af", "c"),
            place("b", "de"),
            place("c", "de"),
            place("e", "f"),
            place("d", ""),
        ],
        "",
        16,
    );
}

#[test]
fn l3_gives_n3_with_a_long_loop_around_parallel_activities() {
    let log = book(&[("abcdefbdceg", 1), ("abdceg", 2), ("abcdefbcdefbdceg", 1)]);
    let model = discover(&log, params()).unwrap();
    assert_net(
        &model,
        &[
            place("", "a"),
            place("af", "b"),
            place("b", "c"),
            place("b", "d"),
            place("c", "e"),
            place("d", "e"),
            place("e", "fg"),
            place("g", ""),
        ],
        "",
        16,
    );
}

#[test]
fn l4_gives_n4_with_several_start_and_end_activities() {
    let log = book(&[("acd", 45), ("bcd", 42), ("ace", 38), ("bce", 22)]);
    let model = discover(&log, params()).unwrap();
    assert_net(
        &model,
        &[
            place("", "ab"),
            place("ab", "c"),
            place("c", "de"),
            place("de", ""),
        ],
        "",
        10,
    );
}

#[test]
fn l5_gives_n5() {
    let log = book(&[
        ("abef", 2),
        ("abecdbf", 3),
        ("abcedbf", 2),
        ("abcdebf", 4),
        ("aebcdbf", 3),
    ]);
    let model = discover(&log, params()).unwrap();
    // Y_L5 as listed in the book, plus the source and sink places.
    assert_net(
        &model,
        &[
            place("", "a"),
            place("a", "e"),
            place("c", "d"),
            place("e", "f"),
            place("ad", "b"),
            place("b", "cf"),
            place("f", ""),
        ],
        "",
        14,
    );
}

// ------------------------------------ documented limitations of the basic α ---

#[test]
fn l6_gets_implicit_places() {
    // g gets four input places; two of them are redundant (implicit), but the
    // basic algorithm cannot tell.
    let log = book(&[("aceg", 2), ("aecg", 3), ("bdfg", 2), ("bfdg", 4)]);
    let model = discover(&log, params()).unwrap();
    assert_net(
        &model,
        &[
            place("", "ab"),
            place("a", "c"),
            place("a", "e"),
            place("b", "d"),
            place("b", "f"),
            place("cd", "g"),
            place("cf", "g"),
            place("de", "g"),
            place("ef", "g"),
            place("g", ""),
        ],
        "",
        23,
    );
}

#[test]
fn l7_disconnects_a_loop_of_length_one() {
    // b follows itself, so b ‖ b and b can be in no place: it is disconnected.
    let log = book(&[("ac", 2), ("abc", 3), ("abbc", 2), ("abbbbc", 1)]);
    let model = discover(&log, params()).unwrap();
    assert_net(
        &model,
        &[place("", "a"), place("a", "c"), place("c", "")],
        "b",
        4,
    );
}

#[test]
fn l8_disconnects_a_loop_of_length_two() {
    // b and c follow each other, so they look parallel and c gets no place.
    let log = book(&[("abd", 3), ("abcbd", 2), ("abcbcbd", 1)]);
    let model = discover(&log, params()).unwrap();
    assert_net(
        &model,
        &[
            place("", "a"),
            place("a", "b"),
            place("b", "d"),
            place("d", ""),
        ],
        "c",
        6,
    );
}

#[test]
fn l9_loses_the_non_local_dependency() {
    // The choice between d and e depends on the earlier a/b, which α cannot
    // see: α(L9) = N4 although ⟨a,c,e⟩ and ⟨b,c,d⟩ never occur in L9.
    let l9 = discover(&book(&[("acd", 45), ("bce", 42)]), params()).unwrap();
    let l4 = discover(
        &book(&[("acd", 45), ("bcd", 42), ("ace", 38), ("bce", 22)]),
        params(),
    )
    .unwrap();
    assert_eq!(l9, l4);
}

// ------------------------------------------------------------- edge cases ---

#[test]
fn single_activity_log() {
    let model = discover(&book(&[("a", 1)]), params()).unwrap();
    assert_net(&model, &[place("", "a"), place("a", "")], "", 2);
}

#[test]
fn discovery_is_deterministic() {
    let log = import("sample-02.csv").log;
    assert_eq!(
        discover(&log, params()).unwrap(),
        discover(&log, params()).unwrap()
    );
}

#[test]
fn orphans_do_not_change_the_model() {
    let mut data = std::fs::read_to_string(data_file("sample-01.csv")).unwrap();
    if !data.ends_with('\n') {
        data.push('\n');
    }
    data.push_str(",\"x\",99\n"); // a row without a case id
    let result = csv_import().read(data.as_bytes()).unwrap();
    assert_eq!(result.orphans.len(), 1);
    assert_eq!(
        discover(&result.log, params()).unwrap(),
        discover(&import("sample-01.csv").log, params()).unwrap()
    );
}

// ----------------------------------------------------------------- errors ---

#[test]
fn empty_log_is_an_error() {
    assert_eq!(discover(&book(&[]), params()), Err(AlphaError::EmptyLog));
}

#[test]
fn empty_trace_is_an_error() {
    let result = discover(&book(&[("a", 1), ("", 1)]), params());
    assert_eq!(result, Err(AlphaError::EmptyTrace(TraceIdx(1))));
    assert_eq!(result.unwrap_err().to_string(), "trace 1 has no events");
}

#[test]
fn projection_errors_are_passed_on() {
    let err = discover(
        &book(&[("ab", 1)]),
        ProjectionParams::new(ActivityKey::new(["org:resource"])),
    )
    .unwrap_err();
    assert!(matches!(
        err,
        AlphaError::Projection(ProjectionError::MissingAttribute { .. })
    ));
    assert_eq!(
        discover(
            &book(&[("ab", 1)]),
            ProjectionParams::new(ActivityKey(vec![]))
        ),
        Err(AlphaError::Projection(ProjectionError::EmptyActivityKey))
    );
}
