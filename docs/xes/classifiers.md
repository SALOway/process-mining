# XES classifiers

In XES, classifiers are part of how a trace is defined. In this library they are 
only metadata. This page explains what a classifier is, why using classifiers the 
way the standard suggests does not fit a system like this one, and what the library 
does instead. It is the English version of the author's analysis of 2026-11-28.

## A classifier is a key function given as data

A classifier takes one event and returns its *identity*: the values of a fixed list 
of attributes. Nothing more. In code terms it is a *key function*: the function 
whose result decides which events count as the same, like the expression after 
`GROUP BY` in SQL. The difference is that a classifier is written down as data (a 
list of keys) instead of code, because it comes from a file or from the user 
interface. The two forms below compute the same identity:

```rust
// As code: a closure, fixed when the program is compiled.
let identity = |e: &Event| {
    vec![
        e.attributes.get("concept:name").cloned(),
        e.attributes.get("lifecycle:transition").cloned(),
    ]
};

// As data: the keys are read from a file or chosen in the user interface.
let keys = ["concept:name", "lifecycle:transition"];
let identity = |e: &Event| -> Vec<_> {
    keys.iter().map(|k| e.attributes.get(k).cloned()).collect()
};

// For an event "Accept", "complete", done by Olha, both give
// [Some(String("Accept")), Some(String("complete"))]: the resource is ignored.
```

In this sketch a missing attribute becomes `None` inside the identity. The 
library's version of the function, `projection::identity`, returns an error that 
names the first missing key instead. It takes the keys of an `ActivityKey`, not of 
a classifier: classifiers read from a file are only metadata here.

The identity is a tuple of values; the standard derives it from the values and does 
not prescribe a text form. For display, tools join the values with `+`, such as 
`Accept+complete`; rust4pm does so, and so does this library. The text is only for 
display: `("a+b", "c")` and `("a", "b+c")` give the same text but are different 
identities.

A classifier is used in one of two ways:

- **to group events into traces**, like `GROUP BY order_id` in SQL: events with the 
  same identity form one trace;
- **to name events**, like `SELECT activity AS name`: each event is replaced by its 
  identity, which turns a trace into a sequence of activities.

The same events give very different results depending on the classifier:

```text
rows:  A:Accept  A:Accept  B:Accept  A:Pay  B:Pay  A:Ship  B:Cancel
       (Olha)    (Olha)    (Petro)   (Olha) (Petro) (Petro) (Olha)

group by order, name by activity:
  A: ⟨Accept, Accept, Pay, Ship⟩
  B: ⟨Accept, Pay, Cancel⟩

group by resource, name by activity:
  Olha:  ⟨Accept, Accept, Pay, Cancel⟩
  Petro: ⟨Accept, Pay, Ship⟩
```

The second grouping is no longer the order process but "the working day of a 
person". This is what the standard means when it says that the notion of a trace 
depends on the classifiers selected.

## What the standard says, and does not

A *classifier* is a name and an ordered list of attribute keys. The values of those 
attributes form the identity of an event (an *event classifier*) or of a trace (a 
*trace classifier*). In practice, an event classifier gives the alphabet of 
activities. The keys of a classifier must be declared as 
[global attributes](standard.md#global-attributes), so every event or trace has 
them. The list of classifiers in a log may be empty, and the requirement on globals 
applies only to declared classifiers.

Events outside traces are related to cases by combining the two kinds: one event 
classifier is assumed to give the name of an event's case, and one trace classifier 
the name of a trace. If the identities match, the event is appended to that trace, 
in the order the events appear in the log; if no trace matches, a new trace is 
built from such events.

The standard's section on event ordering adds that the notion of a trace depends on 
the classifiers the user selects, and that whatever the selection, the order in the 
log is kept. Its example: a log with traces ⟨e11, e12⟩, ⟨e21⟩, ⟨e31, e32, e33⟩ and 
a log-level event e4; if the selected classifiers put e11, e31, e33 and e4 into one 
trace, that trace is ⟨e11, e31, e33, e4⟩.

The standard does not define:

- which event classifier gives the name of a case;
- what happens to events outside traces when no classifier is declared;
- what happens when two traces have the same identity.

## Two readings of the rule

- **Narrow:** classifiers are used only to distribute events that lie outside 
  traces. An event whose case identity matches a trace is appended to it; otherwise 
  a new trace is created; the order is the order in the log. This is how the ProM 
  forum answer cited below explains classifiers.
- **Wide:** classifiers define what a trace is for *all* events. The event ordering 
  example above does this: it puts e11 and e31, stored in different traces, into 
  one.

The two readings are not compatible, and the forum answer does not address the 
example.

## Several views in one file do not work

One XES document cannot correctly hold several views of the same data, for example 
traces by order and traces by resource:

- a trace is not tied to the classifier that produced it;
- global attributes would require the keys of every trace classifier on every trace;
- the events would have to be duplicated.

## Why classifiers are not a processing tool here

- XES was designed around "the file is the whole data set, and it is regrouped in 
  memory", the model of desktop tools such as ProM.
- In this project's direction, data lives in a repository or database, and a file 
  is the result of one query.
- So XES is a transport format and a contract. Its classifiers are optional 
  metadata that inform the receiver, not instructions for processing.
- Another view of the data is a new query or import, not a regrouping of a file on 
  the server. Regrouping is expensive, and with the open questions above it is also 
  ambiguous.
- Aggregated trace attributes, such as a total cost without the costs of the single 
  events, make a view final: it cannot be regrouped at all without losing them.

## What the library does instead

- **Keys are explicit parameters.** The case key and the order key are parameters 
  of the import (or, later, the query); the activity key is a parameter of the 
  analysis and has no default 
  ([decision 0006](../decisions/0006-traces-formed-at-import.md)).
- **CSV import:** the analyst's settings are the metadata of the import; events are 
  grouped by the case key and stable-sorted by the order key, so ties keep the file 
  order.
- **XES import (planned):** traces are taken as finished data; events outside 
  traces are not distributed. They become orphans with one aggregated warning, 
  because the file does not say unambiguously how to distribute them: that is a 
  defect of the transport layer, not something the library should repair with extra 
  parameters ([decision 0010](../decisions/0010-orphans.md)).
- **XES export (planned):** the parameters used to form the traces are written as 
  classifiers, as metadata. Several views go into separate documents, or into a 
  stream without traces that carries all classifiers (and then without trace-level 
  aggregates).
- **Types:** event and trace classifiers are distinct types, so one cannot be 
  passed where the other is expected 
  ([decision 0009](../decisions/0009-distinct-types-over-runtime-checks.md)).
- **Regrouping in memory** may come later as an explicit, opt-in step for small 
  data, with a warning about lost aggregates. The same holds for distributing free 
  events of an XES file. Before building that, it has to be checked how other tools 
  (ProM, PM4Py, Disco, Celonis) actually export XES: whether they write events 
  outside traces at all, and how they encode the case. That is an open question.

## Sources

- ProM Forum, [What exactly are classifiers in XES?][forum], answer by Eric 
  Verbeek, 2020.
- IEEE 1849-2016, sections on classifiers, global attributes and event ordering.

[forum]: https://promforum.win.tue.nl/discussion/1374/what-exactly-are-classifiers-in-xes
