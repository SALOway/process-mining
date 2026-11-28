use std::fmt;
use std::hash::{Hash, Hasher};

use chrono::{DateTime, Utc};
use thiserror::Error;
use uuid::Uuid;

/// Attribute key, e.g. `concept:name`.
///
/// A plain `String` for now; this alias is the single place to switch to
/// interned keys later without touching the rest of the code.
pub type Key = String;

/// Attribute value as defined by the XES standard (elementary values + `list`).
///
/// `container` is intentionally absent: it is not part of the standard.
#[derive(Debug, Clone)]
pub enum AttributeValue {
    String(String),
    DateTime(DateTime<Utc>),
    Int(i64),
    Float(f64),
    Bool(bool),
    Id(Uuid),
    /// Ordered list of child attributes; unlike component attributes, keys may repeat.
    List(Vec<(Key, AttributeValue)>),
}

// Equality and hashing are needed to use values as identities (e.g. activity
// classes). Floats are compared by their bit pattern, which makes equality
// total (`NaN == NaN`) at the price of `0.0 != -0.0`.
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

/// A key occurred twice within one component, which the XES standard forbids.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("duplicate attribute key `{0}`")]
pub struct DuplicateKey(pub Key);

/// Attributes of one component (log, trace or event).
///
/// Invariant: every key occurs at most once. The only way to construct a value
/// is [`TryFrom`], which checks the invariant. Order is the order of the source.
///
/// A vector with linear lookup is used on purpose: components usually carry a
/// handful of attributes, where a linear scan is as fast as hashing and uses
/// less memory. The field is private, so the representation can change later.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Attributes(Vec<(Key, AttributeValue)>);

impl Attributes {
    pub fn get(&self, key: &str) -> Option<&AttributeValue> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &AttributeValue)> {
        self.0.iter().map(|(k, v)| (k.as_str(), v))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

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
