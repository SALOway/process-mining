# The XES standard

XES (eXtensible Event Stream, IEEE 1849-2016) is the standard exchange format for 
event logs. It defines a *meta-model*, what a log consists of, and an XML 
serialization of it. This page summarises the parts of the meta-model that shape 
this library. It paraphrases the standard; for the normative wording, see the 
standard itself.

## Components

- **Log.** A possibly empty collection of traces, followed by a possibly empty list 
  of events. The order of those log-level events matters: it is the order in which 
  they were observed. A log that contains only events and no traces is called a 
  *stream*.
- **Trace.** The events of one case, in the order they were observed.
- **Event.** One observed atomic piece of activity. An event inside a trace clearly 
  belongs to that trace's case. An event at log level does not; relating it to a 
  case needs classifiers ([classifiers.md](classifiers.md)).

## Attributes

Every component (log, trace, event) is described by *attributes*. Within one 
component every key occurs at most once.

An attribute is a component as well. That is why the standard has two different 
ways to put attributes inside an attribute, and calls both "child attributes": one 
is the value of the attribute, the other describes it.

- **Elementary values:** string, date-time (should be given in UTC), integer 
  (64-bit), real (double precision), boolean, and ID (a UUID).
- **List**, the only composite type: the *value* of the attribute is an ordered 
  sequence of attributes. The sequence is not a component, so its elements may 
  repeat keys. Without the sequence the attribute has no value at all, and the 
  standard does not make lists optional.
- **Nested attributes** *describe* an attribute, the way the attributes of an event 
  describe the event. Like any attributes of a component, they have unique keys. 
  Any attribute may have them, a list and the elements of a list included. They are 
  optional for tools: a tool may ignore and discard them, but must still be able to 
  read files that contain them, and should tell the user that some information may 
  be missing.

An event with both, written as a tree:

```text
event
├── amount = 120.5           elementary attribute of the event
│   └── currency = "EUR"     nested attribute: describes the amount
└── items = list             list attribute; its value is the sequence below
    ├── item = "pencil"
    └── item = "paper"       the key repeats: allowed inside a list
```

## Global attributes

A log may declare *global* attributes for traces and for events: a key, a type and 
a default value. A global event attribute is promised to be present on every event 
of the log, whether in a trace or not; a global trace attribute on every trace.

The default value has a narrow purpose: it is used only when a trace or event has 
to be *created* and no value is available. In every other situation the standard 
says it is insignificant and must not be used, so it is not a fallback for missing 
values when reading.

## Classifiers

A *classifier* is a name and an ordered list of attribute keys whose values give an 
event or a trace its *identity*. Classifiers decide how events outside traces are 
related to cases and, in one reading of the standard, what a trace is at all. The 
rules, the gaps in them and what this library does about them are in 
[classifiers.md](classifiers.md).

## Event ordering

Within a trace, and among the events at log level, order matters: it is the order 
in which the events were observed. However classifiers regroup events, that order 
is kept ([classifiers.md](classifiers.md#what-the-standard-says-and-does-not)).

## Extensions

The standard gives no attribute a meaning by itself. *Extensions* do: an extension 
has a name, a key prefix and a URI, and declares attributes with types for each 
kind of component. Among the standard extensions are those behind the keys this 
library uses most:

- `concept:name`: the name of a trace or event (usually the activity);
- `time:timestamp`: when an event happened;
- `lifecycle:transition`: the transaction type, such as `start` or `complete`;
- `org:resource`: who or what executed an event.

## What this library does with it

XES is treated as a transport format and a contract; the analytical model inside 
the library is simpler 
([decision 0007](../decisions/0007-transport-and-analytical-models.md)). XES import 
and export are planned; the rules they will follow are already fixed:

- traces in a file are taken as they are, as finished data;
- events outside traces are not assigned to traces; they become *orphans* and are 
  reported ([decision 0010](../decisions/0010-orphans.md));
- classifiers and globals are kept as metadata for export, not used to regroup 
  events ([decision 0006](../decisions/0006-traces-formed-at-import.md));
- date-times are converted to UTC; nested attributes are dropped with a warning 
  ([decision 0011](../decisions/0011-values-and-unsupported-xes-features.md)).
