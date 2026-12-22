use std::fmt;
use std::hash::{Hash, Hasher};

use chrono::{DateTime, Utc};
use thiserror::Error;
use uuid::Uuid;

/// The key of an attribute, such as `concept:name` or `time:timestamp`.
// A plain `String` for now; this alias is the single place to switch to
// interned keys later without touching the rest of the code.
pub type Key = String;

/// The value of an attribute.
///
/// The variants are the value types of the XES standard: six elementary types
/// and lists. Date-times are stored in UTC.
///
/// Values serve as identities, for example of activities, so they implement
/// [`Eq`] and [`Hash`]. Floats are compared by their bit pattern, which makes
/// equality total: `NaN` equals `NaN`, but `0.0` does not equal `-0.0`. Values
/// of different variants are never equal, so `Int(1)` differs from
/// `String("1")`.
///
/// [`Display`](fmt::Display) writes a value as text: a date-time in RFC 3339, a
/// list as `[key=value, ...]`.
#[derive(Debug, Clone)]
pub enum AttributeValue {
    /// A text.
    String(String),
    /// A point in time, in UTC.
    DateTime(DateTime<Utc>),
    /// A 64-bit signed integer.
    Int(i64),
    /// A 64-bit floating-point number.
    Float(f64),
    /// A boolean.
    Bool(bool),
    /// A universally unique identifier (UUID).
    Id(Uuid),
    /// The value of a list attribute: an ordered sequence of key-value pairs.
    ///
    /// Unlike the attributes of a component, the pairs may repeat keys. They are
    /// the value of the attribute, not nested attributes that describe it; the
    /// model has no place for nested attributes.
    List(Vec<(Key, AttributeValue)>),
}

// Floats are compared and hashed by their bit pattern, see the type's docs.
impl PartialEq for AttributeValue {
    fn eq(&self, other: &Self) -> bool {
        use AttributeValue::*;
        match (self, other) {
            (String(a), String(b)) => a == b,
            (DateTime(a), DateTime(b)) => a == b,
            (Int(a), Int(b)) => a == b,
            (Float(a), Float(b)) => a.to_bits() == b.to_bits(),
            (Bool(a), Bool(b)) => a == b,
            (Id(a), Id(b)) => a == b,
            (List(a), List(b)) => a == b,
            _ => false,
        }
    }
}

impl Eq for AttributeValue {}

impl Hash for AttributeValue {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
        match self {
            AttributeValue::String(v) => v.hash(state),
            AttributeValue::DateTime(v) => v.hash(state),
            AttributeValue::Int(v) => v.hash(state),
            AttributeValue::Float(v) => v.to_bits().hash(state),
            AttributeValue::Bool(v) => v.hash(state),
            AttributeValue::Id(v) => v.hash(state),
            AttributeValue::List(v) => v.hash(state),
        }
    }
}

impl fmt::Display for AttributeValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AttributeValue::String(v) => write!(f, "{v}"),
            AttributeValue::DateTime(v) => write!(f, "{}", v.to_rfc3339()),
            AttributeValue::Int(v) => write!(f, "{v}"),
            AttributeValue::Float(v) => write!(f, "{v}"),
            AttributeValue::Bool(v) => write!(f, "{v}"),
            AttributeValue::Id(v) => write!(f, "{v}"),
            AttributeValue::List(items) => {
                write!(f, "[")?;
                for (i, (k, v)) in items.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{k}={v}")?;
                }
                write!(f, "]")
            }
        }
    }
}

/// The error returned when a key occurs more than once among the attributes of
/// one component.
///
/// The XES standard forbids repeated keys. The error holds the repeated key.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("duplicate attribute key `{0}`")]
pub struct DuplicateKey(pub Key);

/// The attributes of one component: a log, a trace or an event.
///
/// Each attribute is a key with a value, and each key occurs at most once. The
/// attributes keep the order in which they were given.
///
/// `Attributes` are created with [`TryFrom`], which rejects repeated keys, or
/// with [`Default`], which gives no attributes at all.
///
/// # Examples
///
/// ```
/// use stezhka::log::{AttributeValue, Attributes};
///
/// let attributes = Attributes::try_from(vec![
///     ("concept:name".to_string(), AttributeValue::String("Pay".into())),
///     ("cost".to_string(), AttributeValue::Int(40)),
/// ])?;
/// assert_eq!(attributes.get("cost"), Some(&AttributeValue::Int(40)));
/// assert_eq!(attributes.get("org:resource"), None);
///
/// let repeated = vec![
///     ("cost".to_string(), AttributeValue::Int(40)),
///     ("cost".to_string(), AttributeValue::Int(50)),
/// ];
/// assert!(Attributes::try_from(repeated).is_err());
/// # Ok::<(), stezhka::log::DuplicateKey>(())
/// ```
// A vector with linear lookup: components carry a handful of attributes, where
// a linear scan is as fast as hashing and uses less memory. `HashMap` would
// iterate in a different order on every run, `BTreeMap` would lose the order of
// the source (an export would not reproduce the input), and `IndexMap` costs
// extra memory per event for no gain. The field is private, so the
// representation can change.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Attributes(Vec<(Key, AttributeValue)>);

impl Attributes {
    /// Returns the value of the attribute with the given key, or `None` if there
    /// is no such attribute.
    pub fn get(&self, key: &str) -> Option<&AttributeValue> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// Returns an iterator over the keys and values, in the order they were
    /// given.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &AttributeValue)> {
        self.0.iter().map(|(k, v)| (k.as_str(), v))
    }

    /// Returns the number of attributes.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Returns `true` if there are no attributes.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Creates attributes from key-value pairs, keeping their order.
///
/// # Errors
///
/// Returns [`DuplicateKey`] with the first key that occurs a second time.
impl TryFrom<Vec<(Key, AttributeValue)>> for Attributes {
    type Error = DuplicateKey;

    fn try_from(items: Vec<(Key, AttributeValue)>) -> Result<Self, Self::Error> {
        for (i, (key, _)) in items.iter().enumerate() {
            if items[..i].iter().any(|(k, _)| k == key) {
                return Err(DuplicateKey(key.clone()));
            }
        }
        Ok(Self(items))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> AttributeValue {
        AttributeValue::String(v.to_string())
    }

    #[test]
    fn rejects_duplicate_keys() {
        let result = Attributes::try_from(vec![
            ("concept:name".to_string(), s("a")),
            ("concept:name".to_string(), s("b")),
        ]);
        assert_eq!(result, Err(DuplicateKey("concept:name".to_string())));
    }

    #[test]
    fn keeps_source_order_and_finds_by_key() {
        let attrs =
            Attributes::try_from(vec![("b".to_string(), s("2")), ("a".to_string(), s("1"))])
                .unwrap();
        let keys: Vec<&str> = attrs.iter().map(|(k, _)| k).collect();
        assert_eq!(keys, ["b", "a"]);
        assert_eq!(attrs.get("a"), Some(&s("1")));
        assert_eq!(attrs.get("c"), None);
    }

    #[test]
    fn reports_the_first_repeated_key() {
        let result = Attributes::try_from(vec![
            ("a".to_string(), s("1")),
            ("b".to_string(), s("2")),
            ("b".to_string(), s("3")),
            ("a".to_string(), s("4")),
        ]);
        assert_eq!(result, Err(DuplicateKey("b".to_string())));
    }

    #[test]
    fn empty_attributes_are_valid() {
        let attrs = Attributes::try_from(vec![]).unwrap();
        assert!(attrs.is_empty());
        assert_eq!(attrs.len(), 0);
        assert_eq!(attrs, Attributes::default());
    }

    #[test]
    fn list_values_may_repeat_keys() {
        // The uniqueness rule applies to the attributes of a component, not to
        // the children of a list value.
        let list = AttributeValue::List(vec![
            ("item".to_string(), s("x")),
            ("item".to_string(), s("y")),
        ]);
        let attrs = Attributes::try_from(vec![("items".to_string(), list.clone())]).unwrap();
        assert_eq!(attrs.get("items"), Some(&list));
    }

    #[test]
    fn floats_are_equal_by_bits() {
        assert_eq!(
            AttributeValue::Float(f64::NAN),
            AttributeValue::Float(f64::NAN)
        );
        // The price of a total equality: the two zeros differ.
        assert_ne!(AttributeValue::Float(0.0), AttributeValue::Float(-0.0));
    }

    #[test]
    fn values_of_different_types_differ() {
        assert_ne!(AttributeValue::Int(1), AttributeValue::String("1".into()));
        assert_ne!(AttributeValue::Int(1), AttributeValue::Float(1.0));
    }

    #[test]
    fn hashing_agrees_with_equality() {
        use std::collections::HashSet;
        let set: HashSet<AttributeValue> = [
            AttributeValue::Float(f64::NAN),
            AttributeValue::Float(f64::NAN),
            AttributeValue::Int(1),
            AttributeValue::String("1".into()),
        ]
        .into_iter()
        .collect();
        assert_eq!(set.len(), 3);
    }

    #[test]
    fn displays_every_kind() {
        let time = DateTime::parse_from_rfc3339("2026-01-01T10:00:00+02:00")
            .unwrap()
            .with_timezone(&Utc);
        let cases = [
            (s("a b"), "a b"),
            (AttributeValue::DateTime(time), "2026-01-01T08:00:00+00:00"),
            (AttributeValue::Int(-3), "-3"),
            (AttributeValue::Float(1.5), "1.5"),
            (AttributeValue::Bool(true), "true"),
            (
                AttributeValue::Id(Uuid::nil()),
                "00000000-0000-0000-0000-000000000000",
            ),
            (
                AttributeValue::List(vec![
                    ("k".to_string(), AttributeValue::Int(1)),
                    ("k".to_string(), s("v")),
                ]),
                "[k=1, k=v]",
            ),
            (AttributeValue::List(vec![]), "[]"),
        ];
        for (value, text) in cases {
            assert_eq!(value.to_string(), text);
        }
    }
}
