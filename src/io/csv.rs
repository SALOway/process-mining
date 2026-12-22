//! Import of event logs from CSV files.
//!
//! The file is a table with one event per row. A [`CsvImport`] says how to read
//! it: which columns become which attributes, of which types; which attributes
//! identify the case of a row (the case key); and which attribute orders the
//! events of a case (the order key).
//!
//! Rows with the same values of the case key form one trace. Traces appear in
//! the order of the first row of their case. Events are sorted by the order key,
//! and events with equal values keep the order of the file.
//!
//! A column mapped to a key that starts with [`TRACE_PREFIX`] describes the
//! trace, not the event: `trace:concept:name` becomes the attribute
//! `concept:name` of the trace. Its value must be the same in every row of a
//! trace.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt;
use std::fs::File;
use std::path::Path;

use ::csv::StringRecord;
use chrono::{DateTime, NaiveDateTime, Utc};
use thiserror::Error;
use uuid::Uuid;

use super::{ImportReport, ImportResult, ImportWarning};
use crate::log::{
    AttributeValue, Attributes, BuildError, Event, EventLog, EventLogBuilder, Key, LogHeader,
};

/// The prefix of a key that describes the trace rather than the event.
///
/// A column mapped to `trace:concept:name`, for example, gives each trace its
/// `concept:name`, which is where XES keeps the case id. The convention follows
/// PM4Py, which uses the prefix `case:`.
pub const TRACE_PREFIX: &str = "trace:";

/// The type of the values in a column, which decides how a cell is parsed.
///
/// An empty cell gives no attribute, whatever the type. For all types except
/// `String`, spaces around the text are ignored.
///
/// [`Display`](fmt::Display) describes the type for messages, such as
/// `an integer` or `a date-time in the format %d.%m.%Y`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueKind {
    /// Text, taken as it is.
    String,
    /// A 64-bit signed integer.
    Int,
    /// A 64-bit floating-point number.
    Float,
    /// `true` or `false`.
    Bool,
    /// A UUID.
    Id,
    /// A date and time, stored in UTC.
    DateTime {
        /// The format of the text: `None` for RFC 3339, which includes an
        /// offset, or a `chrono` format string such as `%Y-%m-%d %H:%M:%S`. A
        /// value parsed with a format that has no offset is taken as UTC.
        format: Option<String>,
    },
}

impl fmt::Display for ValueKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValueKind::String => write!(f, "text"),
            ValueKind::Int => write!(f, "an integer"),
            ValueKind::Float => write!(f, "a floating-point number"),
            ValueKind::Bool => write!(f, "a boolean"),
            ValueKind::Id => write!(f, "a UUID"),
            ValueKind::DateTime { format: None } => write!(f, "an RFC 3339 date-time"),
            ValueKind::DateTime {
                format: Some(format),
            } => write!(f, "a date-time in the format {format}"),
        }
    }
}

/// How one column of the file becomes an attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnMapping {
    /// The name of the column in the header of the file.
    pub column: String,
    /// The key of the attribute, such as `concept:name`, or
    /// `trace:concept:name` for an attribute of the trace.
    pub key: Key,
    /// The type of the values in the column.
    pub kind: ValueKind,
}

impl ColumnMapping {
    /// Creates a mapping of the column `column` to an attribute with the key
    /// `key` and values of type `kind`.
    pub fn new(column: impl Into<String>, key: impl Into<Key>, kind: ValueKind) -> Self {
        Self {
            column: column.into(),
            key: key.into(),
            kind,
        }
    }
}

/// A CSV import: how to read the file, and the reading itself.
///
/// Columns that are not mapped are ignored.
///
/// # Examples
///
/// ```
/// use stezhka::io::csv::{ColumnMapping, CsvImport, ValueKind};
///
/// let data = "\
/// order,activity,time
/// A,Accept,2026-01-05T09:00:00Z
/// A,Pay,2026-01-05T10:30:00Z
/// B,Accept,2026-01-05T09:15:00Z
/// ,Pay,2026-01-05T11:00:00Z
/// ";
/// let time = ValueKind::DateTime { format: None };
/// let import = CsvImport {
///     columns: vec![
///         ColumnMapping::new("order", "trace:concept:name", ValueKind::String),
///         ColumnMapping::new("activity", "concept:name", ValueKind::String),
///         ColumnMapping::new("time", "time:timestamp", time),
///     ],
///     case_key: vec!["trace:concept:name".into()],
///     order_key: Some("time:timestamp".into()),
/// };
/// let result = import.read(data.as_bytes())?;
///
/// assert_eq!(result.log.trace_count(), 2);
/// assert_eq!(result.log.event_count(), 3);
/// // The last row has no order, so it belongs to no trace.
/// assert_eq!(result.orphans.len(), 1);
/// # Ok::<(), stezhka::io::csv::ImportError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvImport {
    /// The columns to read, and the attributes they become.
    pub columns: Vec<ColumnMapping>,
    /// The keys whose values identify the case of a row. Rows with equal values
    /// form one trace; a row that lacks one of the values is an orphan.
    pub case_key: Vec<Key>,
    /// The key whose values order the events of a trace, or `None` to keep the
    /// order of the file.
    pub order_key: Option<Key>,
}

/// The error returned when a CSV import fails.
#[derive(Debug, Error)]
pub enum ImportError {
    /// The file could not be opened or read.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// The data could not be read as CSV, for example because a row has more
    /// fields than the header.
    #[error(transparent)]
    Csv(#[from] ::csv::Error),
    /// A mapped column is not in the header of the file.
    #[error("column `{0}` is not in the CSV header")]
    MissingColumn(String),
    /// Two columns are mapped to the same key.
    #[error("key `{0}` is mapped from more than one column")]
    DuplicateMappingKey(Key),
    /// A key of the case key or the order key is not mapped from any column.
    #[error("key `{0}` is used as case or order key but no column is mapped to it")]
    UnmappedKey(Key),
    /// The case key has no keys.
    #[error("the case key is empty")]
    EmptyCaseKey,
    /// A column is mapped to an empty key or to the bare prefix `trace:`.
    #[error("column `{0}` is mapped to an empty key")]
    EmptyKey(String),
    /// The order key describes the trace, so it has one value per trace and
    /// cannot order the events of a trace.
    #[error("key `{0}` describes the trace, so it cannot order the events of a trace")]
    OrderKeyOnTrace(Key),
    /// A column that describes the trace has different values in two rows of the
    /// same trace.
    #[error(
        "line {line}, column `{column}`: trace value `{found}` differs from `{existing}` \
         in an earlier row of the same trace"
    )]
    ConflictingTraceValue {
        /// The line of the later row.
        line: u64,
        /// The name of the column.
        column: String,
        /// The value in the earlier row.
        existing: String,
        /// The value in the later row.
        found: String,
    },
    /// A cell cannot be parsed as the type of its column.
    #[error("line {line}, column `{column}`: cannot parse `{value}` as {kind}")]
    InvalidValue {
        /// The line of the cell.
        line: u64,
        /// The name of the column.
        column: String,
        /// The text of the cell.
        value: String,
        /// The type of the column.
        kind: ValueKind,
    },
    /// The log could not be built.
    #[error(transparent)]
    Build(#[from] BuildError),
}

/// One row of a case, before the case becomes a trace.
struct Row {
    attributes: Vec<(Key, AttributeValue)>,
    order: Option<AttributeValue>,
}

/// The rows of one case, collected while the file is read.
struct Case {
    /// One slot per trace column, in the order of the mapping.
    trace_values: Vec<Option<AttributeValue>>,
    rows: Vec<Row>,
}

/// Where the mapped columns are in the file, and which role each one plays.
/// All indices except `positions` point into [`CsvImport::columns`].
struct Layout {
    /// Position in a record of each mapped column, in the order of the mapping.
    positions: Vec<usize>,
    case: Vec<usize>,
    order: Option<usize>,
    trace: Vec<usize>,
}

/// Rows grouped by case, in order of first appearance, and the rows that have
/// no case.
#[derive(Default)]
struct Groups {
    cases: Vec<Case>,
    index: HashMap<Vec<AttributeValue>, usize>,
    orphans: Vec<Event>,
    missing_order: usize,
}

impl Groups {
    /// The case with this identity; a new identity starts an empty case.
    fn case(&mut self, identity: Vec<AttributeValue>, trace_slots: usize) -> &mut Case {
        let i = *self.index.entry(identity).or_insert_with(|| {
            self.cases.push(Case {
                trace_values: vec![None; trace_slots],
                rows: Vec::new(),
            });
            self.cases.len() - 1
        });
        &mut self.cases[i]
    }

    fn report(&self) -> ImportReport {
        let mut report = ImportReport::default();
        if !self.orphans.is_empty() {
            report.warnings.push(ImportWarning::Orphans {
                total: self.orphans.len(),
                free_events: 0,
                no_case_value: self.orphans.len(),
            });
        }
        if self.missing_order > 0 {
            report.warnings.push(ImportWarning::MissingOrderValue {
                count: self.missing_order,
            });
        }
        report
    }
}

/// The key of a trace column without its prefix, or `None` for an event column.
fn trace_key(key: &str) -> Option<&str> {
    key.strip_prefix(TRACE_PREFIX)
}

impl CsvImport {
    /// Imports the CSV file at `path`.
    ///
    /// # Errors
    ///
    /// Returns [`ImportError::Io`] if the file cannot be opened, and otherwise
    /// the same errors as [`read`](Self::read).
    pub fn read_path(&self, path: impl AsRef<Path>) -> Result<ImportResult, ImportError> {
        self.read(File::open(path)?)
    }

    /// Imports CSV data from a reader.
    ///
    /// The first row is the header. Every other row is parsed, put into its case
    /// or kept as an orphan, and at the end the cases become the traces of the
    /// log.
    ///
    /// # Errors
    ///
    /// Returns an error if the parameters contradict each other, such as
    /// [`ImportError::EmptyCaseKey`] or [`ImportError::UnmappedKey`]; if a mapped
    /// column is not in the header ([`ImportError::MissingColumn`]); or if the
    /// data is wrong: a cell that does not parse ([`ImportError::InvalidValue`])
    /// or a trace column with two values in one trace
    /// ([`ImportError::ConflictingTraceValue`]). An error in the data names the
    /// line and the column.
    pub fn read<R: std::io::Read>(&self, reader: R) -> Result<ImportResult, ImportError> {
        self.validate()?;
        let mut csv = ::csv::Reader::from_reader(reader);
        let layout = self.layout(csv.headers()?)?;
        let mut groups = Groups::default();
        for record in csv.records() {
            let record = record?;
            let line = record.position().map_or(0, |p| p.line());
            let values = self.parse_record(&layout, &record, line)?;
            self.group(&layout, &mut groups, values, line)?;
        }
        let report = groups.report();
        Ok(ImportResult {
            log: self.build_log(&layout, groups.cases)?,
            orphans: groups.orphans,
            report,
        })
    }

    fn layout(&self, header: &StringRecord) -> Result<Layout, ImportError> {
        let positions = self
            .columns
            .iter()
            .map(|m| {
                header
                    .iter()
                    .position(|h| h == m.column)
                    .ok_or_else(|| ImportError::MissingColumn(m.column.clone()))
            })
            .collect::<Result<_, _>>()?;
        // Every case and order key is mapped from exactly one column.
        let column_of = |key: &Key| {
            self.columns
                .iter()
                .position(|m| &m.key == key)
                .expect("checked in validate()")
        };
        Ok(Layout {
            positions,
            case: self.case_key.iter().map(column_of).collect(),
            order: self.order_key.as_ref().map(column_of),
            trace: (0..self.columns.len())
                .filter(|&c| trace_key(&self.columns[c].key).is_some())
                .collect(),
        })
    }

    /// One value per mapped column; an empty cell is an absent attribute.
    fn parse_record(
        &self,
        layout: &Layout,
        record: &StringRecord,
        line: u64,
    ) -> Result<Vec<Option<AttributeValue>>, ImportError> {
        self.columns
            .iter()
            .zip(&layout.positions)
            .map(|(mapping, &pos)| {
                let text = record.get(pos).unwrap_or("");
                if text.is_empty() {
                    return Ok(None);
                }
                parse(text, &mapping.kind)
                    .map(Some)
                    .ok_or_else(|| ImportError::InvalidValue {
                        line,
                        column: mapping.column.clone(),
                        value: text.to_string(),
                        kind: mapping.kind.clone(),
                    })
            })
            .collect()
    }

    /// Puts a parsed row into its case, or keeps it as an orphan when a value of
    /// the case key is missing.
    fn group(
        &self,
        layout: &Layout,
        groups: &mut Groups,
        values: Vec<Option<AttributeValue>>,
        line: u64,
    ) -> Result<(), ImportError> {
        let identity: Option<Vec<AttributeValue>> =
            layout.case.iter().map(|&c| values[c].clone()).collect();
        let Some(identity) = identity else {
            groups.orphans.push(self.orphan(values));
            return Ok(());
        };
        let order = layout.order.and_then(|c| values[c].clone());
        if layout.order.is_some() && order.is_none() {
            groups.missing_order += 1;
        }
        let case = groups.case(identity, layout.trace.len());
        self.merge_trace_values(layout, case, &values, line)?;
        case.rows.push(Row {
            attributes: self.event_attributes(values),
            order,
        });
        Ok(())
    }

    /// An orphan keeps everything its row had, under the mapped keys.
    fn orphan(&self, values: Vec<Option<AttributeValue>>) -> Event {
        let attributes = self
            .columns
            .iter()
            .zip(values)
            .filter_map(|(m, v)| Some((m.key.clone(), v?)))
            .collect::<Vec<_>>();
        let attributes = Attributes::try_from(attributes)
            .expect("mapping keys are unique, checked in validate()");
        Event { attributes }
    }

    /// Takes the values of the trace columns of a row into its case. A value that
    /// differs from the one an earlier row of the same trace gave is an error.
    fn merge_trace_values(
        &self,
        layout: &Layout,
        case: &mut Case,
        values: &[Option<AttributeValue>],
        line: u64,
    ) -> Result<(), ImportError> {
        for (slot, &c) in layout.trace.iter().enumerate() {
            let Some(found) = &values[c] else { continue };
            match &case.trace_values[slot] {
                None => case.trace_values[slot] = Some(found.clone()),
                Some(existing) if existing != found => {
                    return Err(ImportError::ConflictingTraceValue {
                        line,
                        column: self.columns[c].column.clone(),
                        existing: existing.to_string(),
                        found: found.to_string(),
                    });
                }
                Some(_) => {}
            }
        }
        Ok(())
    }

    /// The values of the event columns of a row, under their keys.
    fn event_attributes(&self, values: Vec<Option<AttributeValue>>) -> Vec<(Key, AttributeValue)> {
        self.columns
            .iter()
            .zip(values)
            .filter(|(m, _)| trace_key(&m.key).is_none())
            .filter_map(|(m, v)| Some((m.key.clone(), v?)))
            .collect()
    }

    /// Turns the cases into traces, with the events stable-sorted by the order key.
    fn build_log(&self, layout: &Layout, cases: Vec<Case>) -> Result<EventLog, ImportError> {
        let mut builder = EventLogBuilder::new(LogHeader::default());
        for mut case in cases {
            if layout.order.is_some() {
                // `sort_by` is stable: events with equal values keep the file order.
                case.rows
                    .sort_by(|a, b| order_cmp(a.order.as_ref(), b.order.as_ref()));
            }
            builder.begin_trace(self.trace_attributes(layout, case.trace_values))?;
            for row in case.rows {
                builder.push_event(row.attributes)?;
            }
            builder.end_trace()?;
        }
        Ok(builder.build()?)
    }

    /// The values of the trace columns, under their keys without the prefix.
    fn trace_attributes(
        &self,
        layout: &Layout,
        values: Vec<Option<AttributeValue>>,
    ) -> Vec<(Key, AttributeValue)> {
        layout
            .trace
            .iter()
            .zip(values)
            .filter_map(|(&c, v)| {
                let key = trace_key(&self.columns[c].key).expect("a trace column");
                Some((key.to_string(), v?))
            })
            .collect()
    }

    fn validate(&self) -> Result<(), ImportError> {
        for (i, m) in self.columns.iter().enumerate() {
            if self.columns[..i].iter().any(|o| o.key == m.key) {
                return Err(ImportError::DuplicateMappingKey(m.key.clone()));
            }
            if m.key.is_empty() || trace_key(&m.key) == Some("") {
                return Err(ImportError::EmptyKey(m.column.clone()));
            }
        }
        if self.case_key.is_empty() {
            return Err(ImportError::EmptyCaseKey);
        }
        for key in self.case_key.iter().chain(&self.order_key) {
            if !self.columns.iter().any(|m| &m.key == key) {
                return Err(ImportError::UnmappedKey(key.clone()));
            }
        }
        if let Some(key) = &self.order_key
            && trace_key(key).is_some()
        {
            return Err(ImportError::OrderKeyOnTrace(key.clone()));
        }
        Ok(())
    }
}

/// Parses the text of a cell as a value of the given kind, or returns `None`.
fn parse(text: &str, kind: &ValueKind) -> Option<AttributeValue> {
    Some(match kind {
        ValueKind::String => AttributeValue::String(text.to_string()),
        ValueKind::Int => AttributeValue::Int(text.trim().parse().ok()?),
        ValueKind::Float => AttributeValue::Float(text.trim().parse().ok()?),
        ValueKind::Bool => AttributeValue::Bool(text.trim().parse().ok()?),
        ValueKind::Id => AttributeValue::Id(Uuid::parse_str(text.trim()).ok()?),
        ValueKind::DateTime { format: None } => AttributeValue::DateTime(
            DateTime::parse_from_rfc3339(text.trim())
                .ok()?
                .with_timezone(&Utc),
        ),
        ValueKind::DateTime { format: Some(f) } => {
            let text = text.trim();
            let utc = match DateTime::parse_from_str(text, f) {
                Ok(dt) => dt.with_timezone(&Utc),
                Err(_) => NaiveDateTime::parse_from_str(text, f).ok()?.and_utc(),
            };
            AttributeValue::DateTime(utc)
        }
    })
}

/// Compares two values of the order key. Missing values go last; values of
/// different kinds, which one typed column cannot produce, are ordered by kind.
fn order_cmp(a: Option<&AttributeValue>, b: Option<&AttributeValue>) -> Ordering {
    use AttributeValue::*;
    let rank = |v: &AttributeValue| match v {
        Int(_) => 0,
        Float(_) => 1,
        DateTime(_) => 2,
        String(_) => 3,
        Bool(_) => 4,
        Id(_) => 5,
        List(_) => 6,
    };
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => match (a, b) {
            (Int(x), Int(y)) => x.cmp(y),
            (Float(x), Float(y)) => x.total_cmp(y),
            (DateTime(x), DateTime(y)) => x.cmp(y),
            (String(x), String(y)) => x.cmp(y),
            (Bool(x), Bool(y)) => x.cmp(y),
            (Id(x), Id(y)) => x.cmp(y),
            _ => rank(a).cmp(&rank(b)),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::log::TraceIdx;

    fn import(order: bool) -> CsvImport {
        CsvImport {
            columns: vec![
                ColumnMapping::new("case", "trace:concept:name", ValueKind::String),
                ColumnMapping::new("activity", "concept:name", ValueKind::String),
                ColumnMapping::new(
                    "time",
                    "time:timestamp",
                    ValueKind::DateTime { format: None },
                ),
            ],
            case_key: vec!["trace:concept:name".into()],
            order_key: order.then(|| "time:timestamp".into()),
        }
    }

    fn names(result: &ImportResult, trace: usize) -> Vec<String> {
        result
            .log
            .trace_events(TraceIdx(trace))
            .map(|(_, e)| e.attributes.get("concept:name").unwrap().to_string())
            .collect()
    }

    const DATA: &str = "case,activity,time
A,b,2026-01-01T10:05:00+02:00
B,x,2026-01-01T09:00:00Z
A,a,2026-01-01T07:00:00Z
,lost,2026-01-01T09:30:00Z
";

    #[test]
    fn groups_by_case_and_sorts_by_order_key_in_utc() {
        let r = import(true).read(DATA.as_bytes()).unwrap();
        assert_eq!(r.log.trace_count(), 2);
        // 10:05+02:00 = 08:05Z, which is after 07:00Z.
        assert_eq!(names(&r, 0), ["a", "b"]);
        assert_eq!(names(&r, 1), ["x"]);
        let case = r
            .log
            .trace(TraceIdx(0))
            .attributes
            .get("concept:name")
            .unwrap();
        assert_eq!(case.to_string(), "A");
    }

    #[test]
    fn without_order_key_keeps_file_order() {
        let r = import(false).read(DATA.as_bytes()).unwrap();
        assert_eq!(names(&r, 0), ["b", "a"]);
    }

    #[test]
    fn rows_without_case_become_orphans_with_one_warning() {
        let r = import(true).read(DATA.as_bytes()).unwrap();
        assert_eq!(r.orphans.len(), 1);
        assert_eq!(
            r.report.warnings,
            [ImportWarning::Orphans {
                total: 1,
                free_events: 0,
                no_case_value: 1
            }]
        );
    }

    #[test]
    fn unparsable_value_is_an_error_with_location() {
        let data = "case,activity,time\nA,a,yesterday\n";
        let err = import(true).read(data.as_bytes()).unwrap_err();
        assert!(matches!(err, ImportError::InvalidValue { line: 2, .. }));
    }

    #[test]
    fn case_key_must_be_mapped() {
        let mut params = import(false);
        params.case_key = vec!["org:resource".into()];
        let err = params.read(DATA.as_bytes()).unwrap_err();
        assert!(matches!(err, ImportError::UnmappedKey(k) if k == "org:resource"));
    }

    #[test]
    fn order_key_must_be_mapped() {
        let mut params = import(false);
        params.order_key = Some("time:end".into());
        let err = params.read(DATA.as_bytes()).unwrap_err();
        assert!(matches!(err, ImportError::UnmappedKey(k) if k == "time:end"));
    }

    #[test]
    fn case_key_must_not_be_empty() {
        let mut params = import(false);
        params.case_key.clear();
        let err = params.read(DATA.as_bytes()).unwrap_err();
        assert!(matches!(err, ImportError::EmptyCaseKey));
    }

    #[test]
    fn a_key_can_be_mapped_only_once() {
        let mut params = import(false);
        params.columns.push(ColumnMapping::new(
            "activity",
            "trace:concept:name",
            ValueKind::String,
        ));
        let err = params.read(DATA.as_bytes()).unwrap_err();
        assert!(matches!(err, ImportError::DuplicateMappingKey(k) if k == "trace:concept:name"));
    }

    #[test]
    fn mapped_column_must_exist_in_the_header() {
        let mut params = import(false);
        params.columns.push(ColumnMapping::new(
            "resource",
            "org:resource",
            ValueKind::String,
        ));
        let err = params.read(DATA.as_bytes()).unwrap_err();
        assert!(matches!(err, ImportError::MissingColumn(c) if c == "resource"));
    }

    #[test]
    fn parses_every_value_kind() {
        let column = |name: &str, kind| ColumnMapping::new(name, name, kind);
        let params = CsvImport {
            columns: vec![
                column("case", ValueKind::String),
                column("n", ValueKind::Int),
                column("x", ValueKind::Float),
                column("ok", ValueKind::Bool),
                column("id", ValueKind::Id),
                column("rfc", ValueKind::DateTime { format: None }),
                column(
                    "naive",
                    ValueKind::DateTime {
                        format: Some("%Y-%m-%d %H:%M".into()),
                    },
                ),
                column(
                    "zoned",
                    ValueKind::DateTime {
                        format: Some("%Y-%m-%d %H:%M %z".into()),
                    },
                ),
            ],
            case_key: vec!["case".into()],
            order_key: None,
        };
        let id = "67e55044-10b1-426f-9247-bb680e5fe0c8";
        let data = format!(
            "case,n,x,ok,id,rfc,naive,zoned\n\
             A, 42 ,2.5,true,{id},2026-01-01T10:00:00+02:00,2026-01-01 10:00,2026-01-01 10:00 +0200\n"
        );
        let r = params.read(data.as_bytes()).unwrap();
        let (_, e) = r.log.trace_events(TraceIdx(0)).next().unwrap();
        let get = |key: &str| e.attributes.get(key).cloned().unwrap();
        let utc = |text: &str| {
            AttributeValue::DateTime(
                DateTime::parse_from_rfc3339(text)
                    .unwrap()
                    .with_timezone(&Utc),
            )
        };

        assert_eq!(get("n"), AttributeValue::Int(42)); // surrounding spaces trimmed
        assert_eq!(get("x"), AttributeValue::Float(2.5));
        assert_eq!(get("ok"), AttributeValue::Bool(true));
        assert_eq!(get("id"), AttributeValue::Id(Uuid::parse_str(id).unwrap()));
        assert_eq!(get("rfc"), utc("2026-01-01T08:00:00Z"));
        assert_eq!(get("naive"), utc("2026-01-01T10:00:00Z")); // no offset = UTC
        assert_eq!(get("zoned"), utc("2026-01-01T08:00:00Z"));
    }

    #[test]
    fn unparsable_values_of_every_kind_are_errors() {
        let cases = [
            (ValueKind::Int, "4.2"),
            (ValueKind::Float, "abc"),
            (ValueKind::Bool, "yes"),
            (ValueKind::Id, "not-a-uuid"),
            (ValueKind::DateTime { format: None }, "2026-01-01 10:00"),
            (
                ValueKind::DateTime {
                    format: Some("%d.%m.%Y %H:%M".into()),
                },
                "2026-01-01 10:00",
            ),
        ];
        for (kind, text) in cases {
            let params = CsvImport {
                columns: vec![
                    ColumnMapping::new("case", "trace:concept:name", ValueKind::String),
                    ColumnMapping::new("v", "v", kind.clone()),
                ],
                case_key: vec!["trace:concept:name".into()],
                order_key: None,
            };
            let data = format!("case,v\nA,{text}\n");
            let err = params.read(data.as_bytes()).unwrap_err();
            assert!(
                matches!(
                    &err,
                    ImportError::InvalidValue { line: 2, column, value, kind: k }
                        if column == "v" && value == text && *k == kind
                ),
                "{kind:?}: {err}"
            );
        }
    }

    #[test]
    fn invalid_value_message_names_the_place_and_the_type() {
        let params = CsvImport {
            columns: vec![
                ColumnMapping::new("case", "trace:concept:name", ValueKind::String),
                ColumnMapping::new(
                    "when",
                    "time:timestamp",
                    ValueKind::DateTime {
                        format: Some("%d.%m.%Y".into()),
                    },
                ),
            ],
            case_key: vec!["trace:concept:name".into()],
            order_key: None,
        };
        let err = params
            .read("case,when\nA,2026-01-05\n".as_bytes())
            .unwrap_err();
        assert_eq!(
            err.to_string(),
            "line 2, column `when`: cannot parse `2026-01-05` as a date-time in the format %d.%m.%Y"
        );
    }

    #[test]
    fn value_kinds_are_described_for_messages() {
        let described = [
            (ValueKind::String, "text"),
            (ValueKind::Int, "an integer"),
            (ValueKind::Float, "a floating-point number"),
            (ValueKind::Bool, "a boolean"),
            (ValueKind::Id, "a UUID"),
            (
                ValueKind::DateTime { format: None },
                "an RFC 3339 date-time",
            ),
        ];
        for (kind, text) in described {
            assert_eq!(kind.to_string(), text);
        }
    }

    #[test]
    fn empty_cell_is_an_absent_attribute() {
        let data = "case,activity,time\nA,,2026-01-01T07:00:00Z\n";
        let r = import(false).read(data.as_bytes()).unwrap();
        let (_, e) = r.log.trace_events(TraceIdx(0)).next().unwrap();
        assert_eq!(e.attributes.get("concept:name"), None);
        assert_eq!(e.attributes.len(), 1); // only the time; the case went to the trace
    }

    #[test]
    fn text_cells_are_taken_verbatim() {
        let data =
            "case,activity,time\nA, a ,2026-01-01T07:00:00Z\nA,\"b, c\",2026-01-01T08:00:00Z\n";
        let r = import(false).read(data.as_bytes()).unwrap();
        assert_eq!(names(&r, 0), [" a ", "b, c"]);
    }

    #[test]
    fn composite_case_key() {
        let params = CsvImport {
            columns: vec![
                ColumnMapping::new("order", "trace:order", ValueKind::Int),
                ColumnMapping::new("item", "trace:item", ValueKind::String),
                ColumnMapping::new("activity", "concept:name", ValueKind::String),
            ],
            case_key: vec!["trace:order".into(), "trace:item".into()],
            order_key: None,
        };
        let data = "order,item,activity\n1,x,a\n1,y,b\n1,x,c\n2,x,d\n1,,e\n";
        let r = params.read(data.as_bytes()).unwrap();

        // Traces appear in order of the first row of their case.
        assert_eq!(r.log.trace_count(), 3);
        assert_eq!(names(&r, 0), ["a", "c"]);
        assert_eq!(names(&r, 1), ["b"]);
        assert_eq!(names(&r, 2), ["d"]);
        let trace = &r.log.trace(TraceIdx(1)).attributes;
        assert_eq!(trace.get("order"), Some(&AttributeValue::Int(1)));
        assert_eq!(trace.get("item").unwrap().to_string(), "y");
        // A row with only part of the case key is an orphan.
        assert_eq!(r.orphans.len(), 1);
    }

    #[test]
    fn events_without_an_order_value_go_last_with_a_warning() {
        let data = "case,activity,time\n\
                    A,x,\n\
                    A,b,2026-01-01T08:00:00Z\n\
                    A,a,2026-01-01T07:00:00Z\n";
        let r = import(true).read(data.as_bytes()).unwrap();
        assert_eq!(names(&r, 0), ["a", "b", "x"]);
        assert_eq!(
            r.report.warnings,
            [ImportWarning::MissingOrderValue { count: 1 }]
        );
    }

    #[test]
    fn equal_order_values_keep_the_file_order() {
        let data = "case,activity,time\n\
                    A,b,2026-01-01T08:00:00Z\n\
                    A,a,2026-01-01T08:00:00Z\n\
                    A,c,2026-01-01T07:00:00Z\n";
        let r = import(true).read(data.as_bytes()).unwrap();
        assert_eq!(names(&r, 0), ["c", "b", "a"]);
    }

    #[test]
    fn columns_are_found_by_name_and_unmapped_ones_ignored() {
        let data = "time,note,activity,case\n2026-01-01T07:00:00Z,ignored,a,A\n";
        let r = import(false).read(data.as_bytes()).unwrap();
        let (_, e) = r.log.trace_events(TraceIdx(0)).next().unwrap();
        // Attributes follow the order of the mapping, not of the file.
        let keys: Vec<&str> = e.attributes.iter().map(|(k, _)| k).collect();
        assert_eq!(keys, ["concept:name", "time:timestamp"]);
    }

    #[test]
    fn orphans_keep_their_attributes_and_both_warnings_are_reported() {
        let data = format!("{DATA}A,y,\n");
        let r = import(true).read(data.as_bytes()).unwrap();
        assert_eq!(
            r.orphans[0]
                .attributes
                .get("concept:name")
                .unwrap()
                .to_string(),
            "lost"
        );
        assert_eq!(
            r.report.warnings,
            [
                ImportWarning::Orphans {
                    total: 1,
                    free_events: 0,
                    no_case_value: 1
                },
                ImportWarning::MissingOrderValue { count: 1 },
            ]
        );
    }

    #[test]
    fn header_only_gives_an_empty_log() {
        let r = import(true)
            .read("case,activity,time\n".as_bytes())
            .unwrap();
        assert_eq!(r.log.trace_count(), 0);
        assert!(r.orphans.is_empty());
        assert!(r.report.warnings.is_empty());
    }

    #[test]
    fn malformed_csv_is_an_error() {
        let data = "case,activity,time\nA,a,2026-01-01T07:00:00Z,extra\n";
        let err = import(false).read(data.as_bytes()).unwrap_err();
        assert!(matches!(err, ImportError::Csv(_)));
    }

    #[test]
    fn missing_file_is_an_io_error() {
        let err = import(false)
            .read_path("/definitely/not/here.csv")
            .unwrap_err();
        assert!(matches!(err, ImportError::Io(_)));
    }

    fn with_region() -> CsvImport {
        CsvImport {
            columns: vec![
                ColumnMapping::new("case", "trace:concept:name", ValueKind::String),
                ColumnMapping::new("region", "trace:region", ValueKind::String),
                ColumnMapping::new("activity", "concept:name", ValueKind::String),
            ],
            case_key: vec!["trace:concept:name".into()],
            order_key: None,
        }
    }

    #[test]
    fn trace_columns_become_trace_attributes_and_leave_the_events() {
        let data = "case,region,activity\nA,north,a\nA,,b\nB,south,c\n";
        let r = with_region().read(data.as_bytes()).unwrap();
        let trace = &r.log.trace(TraceIdx(0)).attributes;
        let keys: Vec<&str> = trace.iter().map(|(k, _)| k).collect();
        assert_eq!(keys, ["concept:name", "region"]); // prefix removed, mapping order
        assert_eq!(trace.get("region").unwrap().to_string(), "north");
        for (_, e) in r.log.trace_events(TraceIdx(0)) {
            let keys: Vec<&str> = e.attributes.iter().map(|(k, _)| k).collect();
            assert_eq!(keys, ["concept:name"]); // the activity, nothing of the trace
        }
        assert_eq!(names(&r, 0), ["a", "b"]);
    }

    #[test]
    fn a_trace_value_may_come_from_a_later_row() {
        let data = "case,region,activity\nA,,a\nA,north,b\n";
        let r = with_region().read(data.as_bytes()).unwrap();
        let region = r.log.trace(TraceIdx(0)).attributes.get("region").unwrap();
        assert_eq!(region.to_string(), "north");
    }

    #[test]
    fn conflicting_trace_values_are_an_error() {
        let data = "case,region,activity\nA,north,a\nB,south,x\nA,south,b\n";
        let err = with_region().read(data.as_bytes()).unwrap_err();
        assert!(
            matches!(
                &err,
                ImportError::ConflictingTraceValue { line: 4, column, existing, found }
                    if column == "region" && existing == "north" && found == "south"
            ),
            "{err}"
        );
    }

    #[test]
    fn a_case_key_without_the_prefix_stays_on_the_events() {
        let params = CsvImport {
            columns: vec![
                ColumnMapping::new("case", "order", ValueKind::String),
                ColumnMapping::new("activity", "concept:name", ValueKind::String),
            ],
            case_key: vec!["order".into()],
            order_key: None,
        };
        let r = params.read("case,activity\nA,a\nA,b\n".as_bytes()).unwrap();
        assert_eq!(r.log.trace_count(), 1);
        assert!(r.log.trace(TraceIdx(0)).attributes.is_empty());
        let (_, e) = r.log.trace_events(TraceIdx(0)).next().unwrap();
        assert_eq!(e.attributes.get("order").unwrap().to_string(), "A");
    }

    #[test]
    fn orphans_keep_trace_columns_under_the_mapped_key() {
        let data = "case,region,activity\n,north,a\n";
        let r = with_region().read(data.as_bytes()).unwrap();
        let orphan = &r.orphans[0].attributes;
        assert_eq!(orphan.get("trace:region").unwrap().to_string(), "north");
        assert_eq!(orphan.get("concept:name").unwrap().to_string(), "a");
    }

    #[test]
    fn order_key_cannot_be_a_trace_attribute() {
        let mut params = with_region();
        params.order_key = Some("trace:region".into());
        let err = params
            .read("case,region,activity\n".as_bytes())
            .unwrap_err();
        assert!(matches!(err, ImportError::OrderKeyOnTrace(k) if k == "trace:region"));
    }

    #[test]
    fn empty_keys_are_rejected() {
        for key in ["", "trace:"] {
            let mut params = with_region();
            params.columns[1].key = key.into();
            let err = params
                .read("case,region,activity\n".as_bytes())
                .unwrap_err();
            assert!(
                matches!(&err, ImportError::EmptyKey(c) if c == "region"),
                "{key:?}"
            );
        }
    }
}
