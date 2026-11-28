//! CSV import: a full parse driven by explicit parameters.
//!
//! One row = one event. The analyst maps columns to attribute keys and types,
//! names the case key (which rows form one trace) and optionally the order key
//! (how events are ordered inside a trace). Traces appear in order of first
//! occurrence of their case in the file; events are stable-sorted by the order
//! key, so equal values keep the file order.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::fs::File;
use std::path::Path;

use chrono::{DateTime, NaiveDateTime, Utc};
use thiserror::Error;
use uuid::Uuid;

use super::{ImportReport, ImportResult, ImportWarning};
use crate::log::{AttributeValue, Attributes, BuildError, Event, EventLogBuilder, Key, LogHeader};

/// How to parse the text of a cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueKind {
    String,
    Int,
    Float,
    Bool,
    Id,
    /// `None` = RFC 3339 with offset. `Some(format)` = chrono format string;
    /// a value without an offset is taken as UTC. Always stored in UTC.
    DateTime {
        format: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnMapping {
    /// Column name in the CSV header.
    pub column: String,
    /// Attribute key in the log, e.g. `concept:name`.
    pub key: Key,
    pub kind: ValueKind,
}

impl ColumnMapping {
    pub fn new(column: impl Into<String>, key: impl Into<Key>, kind: ValueKind) -> Self {
        Self {
            column: column.into(),
            key: key.into(),
            kind,
        }
    }
}

/// Parameters of a CSV import. Columns that are not mapped are ignored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvImport {
    pub columns: Vec<ColumnMapping>,
    /// Keys whose values identify the case of a row.
    pub case_key: Vec<Key>,
    /// Key to order events within a trace; `None` = file order.
    pub order_key: Option<Key>,
}

#[derive(Debug, Error)]
pub enum ImportError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Csv(#[from] ::csv::Error),
    #[error("column `{0}` is not in the CSV header")]
    MissingColumn(String),
    #[error("key `{0}` is mapped from more than one column")]
    DuplicateMappingKey(Key),
    #[error("key `{0}` is used as case or order key but no column is mapped to it")]
    UnmappedKey(Key),
    #[error("the case key is empty")]
    EmptyCaseKey,
    #[error("line {line}, column `{column}`: cannot parse `{value}` as {kind:?}")]
    InvalidValue {
        line: u64,
        column: String,
        value: String,
        kind: ValueKind,
    },
    #[error(transparent)]
    Build(#[from] BuildError),
}

struct Row {
    attributes: Vec<(Key, AttributeValue)>,
    order: Option<AttributeValue>,
}

impl CsvImport {
    pub fn read_path(&self, path: impl AsRef<Path>) -> Result<ImportResult, ImportError> {
        self.read(File::open(path)?)
    }

    pub fn read<R: std::io::Read>(&self, reader: R) -> Result<ImportResult, ImportError> {
        self.validate()?;
        let mut csv = ::csv::Reader::from_reader(reader);
        let header = csv.headers()?.clone();
        let positions = self
            .columns
            .iter()
            .map(|m| {
                header
                    .iter()
                    .position(|h| h == m.column)
                    .ok_or_else(|| ImportError::MissingColumn(m.column.clone()))
            })
            .collect::<Result<Vec<usize>, _>>()?;

        let mut cases: Vec<(Vec<AttributeValue>, Vec<Row>)> = Vec::new();
        let mut case_index: HashMap<Vec<AttributeValue>, usize> = HashMap::new();
        let mut orphans = Vec::new();
        let mut missing_order = 0u32;

        for record in csv.records() {
            let record = record?;
            let line = record.position().map_or(0, |p| p.line());
            let mut attributes = Vec::with_capacity(self.columns.len());
            for (mapping, &pos) in self.columns.iter().zip(&positions) {
                let text = record.get(pos).unwrap_or("");
                if text.is_empty() {
                    continue; // an empty cell is an absent attribute
                }
                let value =
                    parse(text, &mapping.kind).ok_or_else(|| ImportError::InvalidValue {
                        line,
                        column: mapping.column.clone(),
                        value: text.to_string(),
                        kind: mapping.kind.clone(),
                    })?;
                attributes.push((mapping.key.clone(), value));
            }

            let get = |key: &Key| attributes.iter().find(|(k, _)| k == key).map(|(_, v)| v);
            let case: Option<Vec<AttributeValue>> =
                self.case_key.iter().map(|k| get(k).cloned()).collect();
            let order = self.order_key.as_ref().and_then(|k| get(k).cloned());

            let Some(case) = case else {
                let attributes = Attributes::try_from(attributes)
                    .expect("mapping keys are unique, checked in validate()");
                orphans.push(Event { attributes });
                continue;
            };
            if self.order_key.is_some() && order.is_none() {
                missing_order += 1;
            }
            let i = *case_index.entry(case.clone()).or_insert_with(|| {
                cases.push((case, Vec::new()));
                cases.len() - 1
            });
            cases[i].1.push(Row { attributes, order });
        }

        let mut builder = EventLogBuilder::new(LogHeader::default());
        for (case, mut rows) in cases {
            if self.order_key.is_some() {
                rows.sort_by(|a, b| order_cmp(a.order.as_ref(), b.order.as_ref())); // stable
            }
            let trace_attributes = self.case_key.iter().cloned().zip(case).collect();
            builder.begin_trace(trace_attributes)?;
            for row in rows {
                builder.push_event(row.attributes)?;
            }
            builder.end_trace()?;
        }

        let mut report = ImportReport::default();
        if !orphans.is_empty() {
            report.warnings.push(ImportWarning::Orphans {
                total: orphans.len() as u32,
                free_events: 0,
                no_case_value: orphans.len() as u32,
            });
        }
        if missing_order > 0 {
            report.warnings.push(ImportWarning::MissingOrderValue {
                count: missing_order,
            });
        }

        Ok(ImportResult {
            log: builder.build()?,
            orphans,
            report,
        })
    }

    fn validate(&self) -> Result<(), ImportError> {
        for (i, m) in self.columns.iter().enumerate() {
            if self.columns[..i].iter().any(|o| o.key == m.key) {
                return Err(ImportError::DuplicateMappingKey(m.key.clone()));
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
        Ok(())
    }
}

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

/// Order for the order key. Missing values go last; values of different kinds
/// (which a single typed column cannot produce) are ordered by kind.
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
                ColumnMapping::new("case", "case:id", ValueKind::String),
                ColumnMapping::new("activity", "concept:name", ValueKind::String),
                ColumnMapping::new(
                    "time",
                    "time:timestamp",
                    ValueKind::DateTime { format: None },
                ),
            ],
            case_key: vec!["case:id".into()],
            order_key: order.then(|| "time:timestamp".into()),
        }
    }

    fn names(result: &ImportResult, trace: u32) -> Vec<String> {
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
        let case = r.log.trace(TraceIdx(0)).attributes.get("case:id").unwrap();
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
        params
            .columns
            .push(ColumnMapping::new("activity", "case:id", ValueKind::String));
        let err = params.read(DATA.as_bytes()).unwrap_err();
        assert!(matches!(err, ImportError::DuplicateMappingKey(k) if k == "case:id"));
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
                    ColumnMapping::new("case", "case:id", ValueKind::String),
                    ColumnMapping::new("v", "v", kind.clone()),
                ],
                case_key: vec!["case:id".into()],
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
    fn empty_cell_is_an_absent_attribute() {
        let data = "case,activity,time\nA,,2026-01-01T07:00:00Z\n";
        let r = import(false).read(data.as_bytes()).unwrap();
        let (_, e) = r.log.trace_events(TraceIdx(0)).next().unwrap();
        assert_eq!(e.attributes.get("concept:name"), None);
        assert_eq!(e.attributes.len(), 2);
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
                ColumnMapping::new("order", "order:id", ValueKind::Int),
                ColumnMapping::new("item", "item:id", ValueKind::String),
                ColumnMapping::new("activity", "concept:name", ValueKind::String),
            ],
            case_key: vec!["order:id".into(), "item:id".into()],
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
        assert_eq!(trace.get("order:id"), Some(&AttributeValue::Int(1)));
        assert_eq!(trace.get("item:id").unwrap().to_string(), "y");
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
        assert_eq!(keys, ["case:id", "concept:name", "time:timestamp"]);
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
}
