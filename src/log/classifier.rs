use super::attributes::Key;

/// Name and ordered attribute keys of a classifier, shared by both kinds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassifierDef {
    pub name: String,
    pub keys: Vec<Key>,
}

/// XES event classifier: derives an identity of an event from its attributes.
///
/// The standard defines exactly two kinds of classifiers. They are separate
/// types (not one type with a "scope" field) so that passing the wrong kind is
/// a compile error rather than a runtime check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventClassifier(pub ClassifierDef);

/// XES trace classifier: derives an identity of a trace from its attributes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceClassifier(pub ClassifierDef);

/// Classifiers declared by a log. They are metadata: kept for export, never
/// used by the import to group events.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Classifiers {
    pub event: Vec<EventClassifier>,
    pub trace: Vec<TraceClassifier>,
}
