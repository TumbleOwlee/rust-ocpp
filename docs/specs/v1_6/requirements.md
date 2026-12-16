# OCPP 1.6 — Requirements

OCPP 1.6 message and type behavior. This area specifies date-time handling
only.

Normative. IDs are stable and append-only (OA-R-nnn). Never renumber, never
reuse a retired ID. Boundary behavior and stated limitations live in
[`edge-cases.md`](./edge-cases.md).

Requirements are added through the workflow in [`AGENTS.md`](../../../AGENTS.md):
gate 1 approves the "shall" text before any code is written.

---

## 1. Date-time fields

**OA-R-001** — Serializing a date-time field of a v1.6 type shall produce an
RFC 3339 string in UTC with a literal `Z` designator.

**OA-R-002** — The serialized string shall have no fractional part when the
nanosecond component is zero. Otherwise it shall have exactly 3, 6 or 9
fractional digits, the smallest of those counts that represents the value
exactly.

**OA-R-003** — Deserializing a date-time field of a v1.6 type shall accept
exactly the strings that the codegen date-time adapter accepts, and shall yield
the equivalent instant in UTC.

**OA-R-004** — Deserializing a string that is not accepted under OA-R-003, or
that has no offset, shall fail with a deserialization error carrying a message
that names the cause of the failure, never a panic.

**OA-R-005** — An optional date-time field of a v1.6 type shall be omitted from
the serialized output when absent.

**OA-R-006** — An optional date-time field of a v1.6 type shall deserialize to
an absent value when the field is missing or is JSON `null`.
