# OCPP 1.6 — API Contract

The area's stable public surface. Changing anything here is a normative change
and goes through gate 1.

---

## Types

Every date-time field in the v1.6 types has the type `jiff::Timestamp`, or
`Option<jiff::Timestamp>` when the field is optional in OCPP 1.6. The crate
exports no `chrono` type.
