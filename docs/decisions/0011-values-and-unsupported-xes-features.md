# 0011. Attribute values, time, and unsupported XES features

- Status: accepted
- Date: 2026-11-28

## Context

Attribute values come from CSV cells and, later, XES files. They are compared when 
they form identities (activities, cases), sorted when they order events, and must 
survive an export. Real logs mix time zones.

## Decision

- **Types** are exactly those of the standard: string, date-time, integer, float, 
  boolean, UUID, and list. A list is a value: an ordered sequence of key–value 
  pairs, whose keys may repeat and whose elements may be lists again. The standard 
  does not make lists optional, and dropping one would leave the attribute without 
  a value.
- **Time** is stored as `DateTime<Utc>`. UTC is the technical world standard, and 
  XES asks for it. Offsets in the source are converted on import; a value without 
  an offset is taken as UTC.
- **Nested attributes** are not supported in the MVP. They are not values but 
  attributes that describe an attribute, as the attributes of an event describe the 
  event. The standard makes them optional: a tool may read and discard them if it 
  tells the user. The XES import will do so with a warning, for the nested 
  attributes of lists and of their elements as well.
- **Unparsable values** are an import error with line and column, not a special 
  "none" value.
- **Equality** is by type and value: `Int(1)` and `String("1")` differ. Floats 
  compare by bit pattern, so `NaN` equals `NaN`, at the price of `0.0 ≠ -0.0`.

## Consequences

- Identities and orderings are well-defined for every value.
- The original offset of a timestamp is not kept.
- What a source says about an attribute through nested attributes, such as the 
  currency of an amount, is lost; the warning says so.
- Two activities can share a display label while being different classes, when the 
  same text comes with different types. With typed CSV columns this cannot happen; 
  with XES it could.

## Alternatives considered

- **`DateTime<FixedOffset>`**, keeping the original offset. More information, but 
  comparisons and exports become harder, and the standard asks for UTC anyway.
- **A `None` value for what could not be parsed** (as in rust4pm). It hides data 
  errors until much later.
- **Supporting nested attributes.** Every attribute would carry attributes of its 
  own, and every rule about values would need an answer for them: do they take part 
  in identities, in ordering, in equality. Not needed by any algorithm of the MVP, 
  and the standard allows dropping them.
- **Dropping lists as well**, since they too put attributes inside an attribute. 
  Not allowed by the standard, and the attribute would lose its value, not just a 
  description of it.
