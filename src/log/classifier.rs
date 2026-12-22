use super::attributes::Key;

/// The definition of a classifier: a name and a list of attribute keys.
///
/// The values of the attributes with these keys, in this order, form the
/// identity that the classifier gives an event or a trace. Both kinds of
/// classifiers, [`EventClassifier`] and [`TraceClassifier`], consist of such a
/// definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassifierDef {
    /// The name of the classifier, such as `Activity`.
    pub name: String,
    /// The keys of the attributes that form the identity, in order.
    pub keys: Vec<Key>,
}

/// An event classifier declared by a log: a named list of attribute keys that tells
/// which events count as the same.
///
/// Two events belong to the same class when their values for these keys are equal.
/// A classifier with the key `concept:name`, for example, puts all events named
/// "Pay" into one class, the activity "Pay"; one with the keys `concept:name` and
/// `lifecycle:transition` tells the start of "Pay" from its completion. XES files
/// declare classifiers so that tools know which views of the log are meant.
///
/// In this library classifiers are metadata of a log. They are kept so that an
/// export can write them, but nothing in the library groups or names events by
/// them; an analysis takes an explicit
/// [`ActivityKey`](crate::projection::ActivityKey) instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventClassifier(pub ClassifierDef);

/// A trace classifier declared by a log: a named list of attribute keys that tells
/// which traces count as the same case.
///
/// Like an [`EventClassifier`], it is metadata of a log and is not used to group
/// events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceClassifier(pub ClassifierDef);

/// The classifiers declared by a log, by kind.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Classifiers {
    /// The event classifiers, in the order of their declaration.
    pub event: Vec<EventClassifier>,
    /// The trace classifiers, in the order of their declaration.
    pub trace: Vec<TraceClassifier>,
}
