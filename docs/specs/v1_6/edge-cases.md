# OCPP 1.6 — Edge Cases and Known Limitations

Boundary behavior, error semantics, and behavior that is ugly on purpose.
An entry here is a decision, not an oversight. Reversing one goes through
gate 1.

---

## Sub-second precision is kept on serialize

**What happens:** A v1.6 date-time with a sub-second part serializes with it,
for example `2023-01-15T14:30:00.500Z`.
**Why:** The v1.6 output stays byte-identical to the output of crate version 4.
This differs from v2.0.1 and v2.1, which drop sub-seconds.
**Cites:** OA-R-002

## Parsing follows the codegen adapter rules

**What happens:** v1.6 parsing rejects non-RFC 3339 forms, rejects a missing
offset, and clamps a leap second to `:59`, as the codegen adapter does. Crate
version 4 also accepted an offset without a colon (`+0200`), an expanded year
(`+002023-…`), and whitespace before or after the date-time. Version 5 rejects
all three. Serializing an instant before year 0000 in UTC fails with a
serialization error.
**Why:** One parsing rule for all versions. See the codegen edge cases "Only
strict RFC 3339 is accepted", "Leap second is clamped" and "Range is limited by
the timestamp type".
**Cites:** OA-R-001, OA-R-003, OA-R-004
