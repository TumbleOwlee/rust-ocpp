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
(bracket annotation), `2023-01-15T14:30:00+0200` (offset without colon) and
`+002023-01-15T14:30:00Z` (expanded year). A string with no offset is rejected.
The adapter accepts `-00:00`, a lowercase `t` or `z`, and a space as the
separator. It accepts fractional seconds of any length and truncates them to
nanoseconds.
**Why:** The OCA schemas declare `date-time`, which is RFC 3339. Accepting more
forms would make this crate more lenient than the schemas allow.
**Cites:** CG-R-002, CG-R-003

## Leap second is clamped

**What happens:** The adapter accepts `2023-01-15T23:59:60Z` and parses it as
`2023-01-15T23:59:59Z`.
**Why:** The timestamp type has no leap-second value. Rejecting the input would
discard a message that is valid RFC 3339.
**Cites:** CG-R-002
