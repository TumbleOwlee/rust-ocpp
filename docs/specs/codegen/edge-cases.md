# Codegen — Edge Cases and Known Limitations

Boundary behavior, error semantics, and behavior that is **ugly on purpose**.

Read this before "fixing" something in this area that looks wrong. An entry here
is a decision, not an oversight — reversing one is a normative change and goes
through gate 1.

---

## Empty identifier string

**What happens:** The identifier-string validator accepts `""`.
**Why:** The regex quantifier is `*`, not `+`, and the OCA schemas express
required-ness through field presence rather than through a minimum length on
`identifierString`. Emptiness is the schema's business, not the charset check's.
**Cites:** CG-R-006

## Sub-second precision is dropped on serialize

**What happens:** A date-time carrying milliseconds serializes without them;
round-tripping through the adapter is lossy.
**Why:** OCPP timestamps are specified to second precision. Emitting more
precision than the protocol defines invites peers to depend on it.
**Cites:** CG-R-001

## v2.0.1 emits no decimal range validators

**What happens:** `validator.rs` under v2.0.1 contains only the
identifier-string validator; the decimal range validators exist under v2.1 only.
**Why:** They are emitted per distinct bound pair found in the schemas, and the
2.0.1 schemas declare none. Their absence is generator output, not an omission.
**Cites:** CG-R-008

## Only strict RFC 3339 is accepted

**What happens:** The adapter rejects date-time forms that are not RFC 3339,
even though the underlying parser can read them: `2023-01-15T14:30Z` (no
seconds), `20230115T143000Z` (basic format), `2023-01-15T14:30:00Z[UTC]`
(bracket annotation), `2023-01-15T14:30:00+0200` (offset without colon),
`2023-01-15T14:30:00+02` (offset with hours only), `2023-01-15T14:30:00+02:00:30`
(offset with seconds), `2023-01-15T14:30:00,5Z` (comma before the fraction) and
`+002023-01-15T14:30:00Z` (expanded year). A string with no offset is rejected.
The adapter accepts `-00:00`, a lowercase `t` or `z`, and a space as the
separator. It accepts fractional seconds of any length and truncates them to
nanoseconds.
**Why:** The OCA schemas declare `date-time`, which is RFC 3339. Accepting more
forms would make this crate more lenient than the schemas allow.
**Cites:** CG-R-002, CG-R-003

## Leap second is clamped

**What happens:** The adapter accepts second `60` at any time of day and parses
it as second `59` of the same minute. It keeps a fractional part. For example,
`2023-01-15T23:59:60Z` becomes `2023-01-15T23:59:59Z`, and
`2023-01-15T10:00:60.5Z` becomes `2023-01-15T10:00:59.5Z`.
**Why:** The timestamp type has no leap-second value. Rejecting the input would
discard a message that is valid RFC 3339. The adapter does not check whether a
leap second actually occurred at that instant. Crate version 4 did not check
this either.
**Cites:** CG-R-002

## Range is limited by the timestamp type

**What happens:** The adapter rejects an instant after
`9999-12-30T22:00:00.999999999Z` or before `-9999-01-02T01:59:59Z` with the
parser's message, for example `9999-12-31T23:59:59Z`. Serializing an instant
before year 0000 in UTC fails with a serialization error. Such an instant
results from parsing `0000-01-01T00:00:00+01:00`.
**Why:** `jiff::Timestamp` has no value outside this range. RFC 3339 cannot
express a year below 0000.
**Cites:** CG-R-001, CG-R-002
