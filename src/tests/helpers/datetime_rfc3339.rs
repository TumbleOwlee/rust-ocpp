//! Tests for the generated RFC3339 date-time serde adapter.
//!
//! Specified by CG-R-001..005 and CG-R-010 in `docs/specs/codegen/requirements.md`.
//!
//! The adapter is exercised through real serde derives rather than by calling
//! `serialize`/`deserialize` directly — the field attribute is how consumers reach
//! it, and it is the attribute path that a regeneration could break.
//!
//! Every protocol version gets its own byte-identical copy of the helper, so the
//! test bodies are generated once per version by [`datetime_helper_tests`]. The
//! copies are separate code and are counted separately by coverage; asserting on
//! one of them says nothing about the other.

macro_rules! datetime_helper_tests {
    ($modname:ident, $required:literal, $optional:literal) => {
        mod $modname {
            use jiff::Timestamp;
            use serde::{Deserialize, Serialize};

            #[derive(Serialize, Deserialize, Debug, PartialEq)]
            struct Required {
                #[serde(with = $required)]
                ts: Timestamp,
            }

            #[derive(Serialize, Deserialize, Debug, PartialEq)]
            struct Optional {
                #[serde(with = $optional)]
                ts: Option<Timestamp>,
            }

            /// The message a deserialization error carries, with serde's positional
            /// `at line L column C` suffix removed. The position varies with input
            /// length, so comparing whole messages would let a canned error string
            /// masquerade as a forwarded one.
            fn parse_message(err: &serde_json::Error) -> String {
                let rendered = err.to_string();
                match rendered.split_once(" at line ") {
                    Some((message, _position)) => message.to_string(),
                    None => rendered,
                }
            }

            fn at(rfc3339: &str) -> Timestamp {
                rfc3339
                    .parse::<Timestamp>()
                    .expect("test vector is a valid RFC3339 timestamp")
            }

            fn read(rfc3339: &str) -> Result<Required, serde_json::Error> {
                serde_json::from_str(&format!(r#"{{"ts":"{rfc3339}"}}"#))
            }

            #[test]
            /// CG-R-001 — Serializing a UTC date-time through the emitted RFC3339 adapter
            /// shall produce an RFC3339 string with whole-second precision and a literal
            /// `Z` UTC designator, discarding any sub-second component.
            fn it_datetime_serializes_second_precision_with_z() {
                let value = Required {
                    ts: at("2023-01-15T14:30:00.512Z"),
                };

                let json = serde_json::to_string(&value).expect("serialization cannot fail");

                assert_eq!(json, r#"{"ts":"2023-01-15T14:30:00Z"}"#);
            }

            #[test]
            /// CG-R-002 — Deserializing through the emitted RFC3339 adapter shall accept any
            /// valid RFC3339 timestamp, including one carrying a non-UTC offset, and shall
            /// yield the equivalent instant expressed in UTC.
            fn it_datetime_deserializes_offset_as_utc() {
                let value: Required = serde_json::from_str(r#"{"ts":"2023-01-15T09:30:00-05:00"}"#)
                    .expect("a valid RFC3339 timestamp with an offset is accepted");

                assert_eq!(value.ts, at("2023-01-15T14:30:00Z"));
            }

            #[test]
            /// CG-R-003 — Deserializing a string that is not a valid RFC3339 timestamp shall
            /// fail with a deserialization error carrying a message that names the cause
            /// of the failure, never a panic.
            fn it_datetime_rejects_malformed_string() {
                let bad_character =
                    serde_json::from_str::<Required>(r#"{"ts":"2023-01-15T14:30:00X"}"#)
                        .expect_err("a non-RFC3339 string is rejected");
                let truncated = serde_json::from_str::<Required>(r#"{"ts":"2023-01-15T14:30"}"#)
                    .expect_err("a truncated timestamp is rejected");

                for err in [&bad_character, &truncated] {
                    assert_eq!(err.classify(), serde_json::error::Category::Data);
                    assert!(
                        !parse_message(err).is_empty(),
                        "expected a parse message, got an empty error"
                    );
                    assert!(
                        !err.to_string().contains("invalid type"),
                        "expected a parse failure, not serde's generic type mismatch: {err}"
                    );
                }

                // The two inputs fail for different reasons — a disallowed character versus
                // a string that ends early — so a forwarded parse message differs between
                // them. A single canned error string would not. This pins "a message that
                // names the cause" without pinning the parser's wording, which is not ours to
                // depend on.
                assert_ne!(
                    parse_message(&bad_character),
                    parse_message(&truncated),
                    "expected the cause of the failure to reach the caller, \
                     but both inputs produced the same message"
                );
            }

            #[test]
            /// CG-R-001 — Serializing a UTC date-time through the emitted RFC3339 adapter
            /// shall produce an RFC3339 string with whole-second precision and a literal
            /// `Z` UTC designator, discarding any sub-second component.
            fn it_datetime_floors_pre_1970_subsecond_toward_past() {
                let value = Required {
                    ts: at("1969-12-31T23:59:59.5Z"),
                };

                let json = serde_json::to_string(&value).expect("serialization cannot fail");

                assert_eq!(json, r#"{"ts":"1969-12-31T23:59:59Z"}"#);
            }

            #[test]
            /// CG-R-001 — Serializing an instant before year 0000 in UTC fails with a
            /// serialization error (edge case "Range is limited by the timestamp type").
            fn it_datetime_serialize_rejects_negative_year() {
                let value = Required {
                    ts: at("0000-01-01T00:00:00+01:00"),
                };

                let err = serde_json::to_string(&value)
                    .expect_err("an instant before year 0000 cannot be RFC3339");

                assert!(!err.to_string().is_empty());
            }

            #[test]
            /// CG-R-002 — Deserializing through the emitted RFC3339 adapter shall accept any
            /// valid RFC3339 timestamp, including one carrying a non-UTC offset, and shall
            /// yield the equivalent instant expressed in UTC.
            fn it_datetime_normalizes_positive_offset_to_z() {
                let value = read("2023-01-15T16:30:00+02:00")
                    .expect("a valid RFC3339 timestamp with an offset is accepted");

                assert_eq!(value.ts, at("2023-01-15T14:30:00Z"));
                assert_eq!(
                    serde_json::to_string(&value).expect("serialization cannot fail"),
                    r#"{"ts":"2023-01-15T14:30:00Z"}"#
                );
            }

            #[test]
            /// CG-R-002 — The adapter accepts `-00:00`, a lowercase `t` or `z`, and a space
            /// as the separator (edge case "Only strict RFC 3339 is accepted").
            fn it_datetime_accepts_rfc3339_variants() {
                for form in [
                    "2023-01-15T14:30:00-00:00",
                    "2023-01-15T14:30:00z",
                    "2023-01-15t14:30:00Z",
                    "2023-01-15 14:30:00Z",
                ] {
                    let value = read(form).unwrap_or_else(|e| panic!("{form} rejected: {e}"));
                    assert_eq!(value.ts, at("2023-01-15T14:30:00Z"), "{form}");
                }
            }

            #[test]
            /// CG-R-002 — The adapter accepts second `60` at any time of day and parses it
            /// as second `59` of the same minute, keeping a fractional part (edge case
            /// "Leap second is clamped").
            fn it_datetime_accepts_leap_second_as_59() {
                for (form, expected) in [
                    ("2023-01-15T23:59:60Z", "2023-01-15T23:59:59Z"),
                    ("2023-01-15T10:00:60.5Z", "2023-01-15T10:00:59.5Z"),
                ] {
                    let value = read(form).unwrap_or_else(|e| panic!("{form} rejected: {e}"));
                    assert_eq!(value.ts, at(expected), "{form}");
                }
            }

            #[test]
            /// CG-R-002 — The adapter accepts fractional seconds of any length.
            fn it_datetime_accepts_fraction_of_any_length() {
                for (form, nanos) in [
                    ("2023-01-15T14:30:00.5Z", 500_000_000),
                    ("2023-01-15T14:30:00.512Z", 512_000_000),
                    ("2023-01-15T14:30:00.123456789Z", 123_456_789),
                ] {
                    let value = read(form).unwrap_or_else(|e| panic!("{form} rejected: {e}"));
                    assert_eq!(value.ts.subsec_nanosecond(), nanos, "{form}");
                    assert_eq!(value.ts.as_second(), at("2023-01-15T14:30:00Z").as_second());
                }
            }

            #[test]
            /// CG-R-002 — The adapter truncates fractional seconds beyond nanoseconds
            /// without rounding.
            fn it_datetime_truncates_fraction_beyond_nanoseconds() {
                let value = read("2023-01-15T14:30:00.123456789999Z")
                    .expect("a fraction longer than 9 digits is accepted");

                assert_eq!(value.ts.subsec_nanosecond(), 123_456_789);
            }

            #[test]
            /// CG-R-003 — A string with no offset is not a valid RFC3339 timestamp and fails
            /// with a deserialization error.
            fn it_datetime_rejects_missing_offset() {
                let err = read("2023-01-15T14:30:00").expect_err("a missing offset is rejected");

                assert_eq!(err.classify(), serde_json::error::Category::Data);
                assert!(!parse_message(&err).is_empty());
            }

            #[test]
            /// CG-R-003 — The adapter rejects date-time forms that are not RFC 3339 even
            /// though the underlying parser can read them.
            fn it_datetime_rejects_non_rfc3339_forms() {
                let mut messages = Vec::new();
                for form in [
                    "2023-01-15T14:30Z",
                    "20230115T143000Z",
                    "2023-01-15T14:30:00Z[UTC]",
                    "2023-01-15T14:30:00+0200",
                    "2023-01-15T14:30:00+02",
                    "2023-01-15T14:30:00+02:00:30",
                    "2023-01-15T14:30:00,5Z",
                    "+002023-01-15T14:30:00Z",
                    "2023-01-15T14:30:00.Z",
                ] {
                    let err = read(form).expect_err(form);
                    assert_eq!(err.classify(), serde_json::error::Category::Data, "{form}");
                    let message = parse_message(&err);
                    assert!(!message.is_empty(), "{form}");
                    assert!(!message.contains("invalid type"), "{form}: {message}");
                    messages.push(message);
                }
                // Distinct causes yield distinct messages: not one canned string.
                messages.sort();
                messages.dedup();
                assert!(messages.len() > 1, "{messages:?}");
            }

            #[test]
            /// CG-R-003 — RFC 3339 limits the offset hour to 00 to 23. An offset hour of 24
            /// or 25 is rejected, even though the underlying parser can read it.
            fn it_datetime_rejects_offset_hour_beyond_23() {
                for form in [
                    "2023-01-15T14:30:00+24:00",
                    "2023-01-15T14:30:00-24:00",
                    "2023-01-15T14:30:00+25:59",
                ] {
                    let err = read(form).expect_err(form);
                    assert_eq!(err.classify(), serde_json::error::Category::Data, "{form}");
                    assert!(!parse_message(&err).is_empty(), "{form}");
                }

                // The largest valid offset hour still parses.
                let edge = read("2023-01-15T14:30:00+23:59").expect("offset hour 23 is accepted");
                assert_eq!(edge.ts, at("2023-01-14T14:31:00Z"));
            }

            #[test]
            /// CG-R-003 — Where the parser rejects a well-shaped string, the failure carries
            /// the parser's message.
            fn it_datetime_forwards_parser_message_for_invalid_values() {
                let input = "2023-13-15T14:30:00Z";
                let expected = input
                    .parse::<Timestamp>()
                    .expect_err("month 13 is invalid")
                    .to_string();

                let err = read(input).expect_err("month 13 is rejected");

                assert_eq!(parse_message(&err), expected);
            }

            #[test]
            /// CG-R-003 — The adapter rejects an instant after `9999-12-30T22:00:00.999999999Z`
            /// with the parser's message (edge case "Range is limited by the timestamp type").
            fn it_datetime_rejects_instant_beyond_jiff_range() {
                let err = read("9999-12-31T23:59:59Z").expect_err("beyond the range");

                assert_eq!(err.classify(), serde_json::error::Category::Data);
                assert!(!parse_message(&err).is_empty());
            }

            #[test]
            /// CG-R-010 — The optional variant of the adapter shall serialize and deserialize
            /// a present value with the same observable semantics as the non-optional
            /// variant.
            fn it_datetime_option_applies_same_rules() {
                let value: Optional =
                    serde_json::from_str(r#"{"ts":"2023-01-15T16:30:00.123456789999+02:00"}"#)
                        .expect("offset and long fraction are accepted");
                let ts = value.ts.expect("present value");

                assert_eq!(ts.as_second(), at("2023-01-15T14:30:00Z").as_second());
                assert_eq!(ts.subsec_nanosecond(), 123_456_789);
                assert_eq!(
                    serde_json::to_string(&value).expect("serialization cannot fail"),
                    r#"{"ts":"2023-01-15T14:30:00Z"}"#
                );

                let err = serde_json::from_str::<Optional>(r#"{"ts":"2023-01-15T14:30:00+0200"}"#)
                    .expect_err("an offset without a colon is rejected");
                assert_eq!(err.classify(), serde_json::error::Category::Data);
                assert!(!parse_message(&err).is_empty());
            }

            #[test]
            /// CG-R-004 — The optional variant of the adapter shall serialize an absent value
            /// as JSON `null`, and shall deserialize JSON `null` to an absent value.
            fn it_datetime_option_roundtrips_null() {
                let absent = Optional { ts: None };

                let json = serde_json::to_string(&absent).expect("serialization cannot fail");
                assert_eq!(json, r#"{"ts":null}"#);

                let parsed: Optional =
                    serde_json::from_str(r#"{"ts":null}"#).expect("null is accepted");
                assert_eq!(parsed, absent);
            }

            #[test]
            /// CG-R-010 — The optional variant of the adapter shall serialize and deserialize
            /// a present value with the same observable semantics as the non-optional
            /// variant.
            fn it_datetime_option_roundtrips_present_value() {
                let present = Optional {
                    ts: Some(at("2023-01-15T14:30:00Z")),
                };

                let json = serde_json::to_string(&present).expect("serialization cannot fail");
                assert_eq!(json, r#"{"ts":"2023-01-15T14:30:00Z"}"#);

                let parsed: Optional = serde_json::from_str(&json).expect("round-trip parses");
                assert_eq!(parsed, present);
            }

            #[test]
            /// CG-R-005 — Deserializing JSON `null` through the non-optional adapter shall fail
            /// with a deserialization error.
            fn it_datetime_required_rejects_null() {
                let err = serde_json::from_str::<Required>(r#"{"ts":null}"#)
                    .expect_err("null is not a timestamp");

                assert_eq!(err.classify(), serde_json::error::Category::Data);
            }
        }
    };
}

#[cfg(feature = "v2_0_1")]
datetime_helper_tests!(
    v2_0_1,
    "crate::v2_0_1::helpers::datetime_rfc3339",
    "crate::v2_0_1::helpers::datetime_rfc3339::option"
);

#[cfg(feature = "v2_1")]
datetime_helper_tests!(
    v2_1,
    "crate::v2_1::helpers::datetime_rfc3339",
    "crate::v2_1::helpers::datetime_rfc3339::option"
);
