//! Tests for date-time fields of the v1.6 types.
//!
//! Specified by OA-R-001..006 in `docs/specs/v1_6/requirements.md`. They run
//! against real v1.6 types: `HeartbeatResponse.current_time` is a required field and
//! `IdTagInfo.expiry_date` an optional one.

use jiff::Timestamp;
use serde_json::error::Category;

use crate::v1_6::messages::heart_beat::HeartbeatResponse;
use crate::v1_6::types::{AuthorizationStatus, IdTagInfo};

/// Unix second of `2023-01-15T14:30:00Z`.
const BASE: i64 = 1_673_793_000;

fn instant(second: i64, nanosecond: i32) -> Timestamp {
    Timestamp::new(second, nanosecond).expect("test vector is inside the timestamp range")
}

fn heartbeat(rfc3339: &str) -> Result<HeartbeatResponse, serde_json::Error> {
    serde_json::from_str(&format!(r#"{{"currentTime":"{rfc3339}"}}"#))
}

fn heartbeat_json(ts: Timestamp) -> String {
    serde_json::to_string(&HeartbeatResponse { current_time: ts })
        .expect("serialization cannot fail")
}

fn id_tag_info(expiry_date: Option<Timestamp>) -> IdTagInfo {
    IdTagInfo {
        expiry_date,
        parent_id_tag: None,
        status: AuthorizationStatus::Accepted,
    }
}

/// The message of a deserialization error without serde's `at line L column C` suffix.
fn message(err: &serde_json::Error) -> String {
    let rendered = err.to_string();
    match rendered.split_once(" at line ") {
        Some((message, _position)) => message.to_string(),
        None => rendered,
    }
}

#[test]
/// OA-R-001 — Serializing a date-time field of a v1.6 type shall produce an RFC 3339
/// string in UTC with a literal `Z` designator.
fn it_v1_6_datetime_serializes_utc_z() {
    let from_offset = heartbeat("2023-01-15T16:30:00+02:00").expect("offset input is accepted");

    assert_eq!(
        heartbeat_json(from_offset.current_time),
        r#"{"currentTime":"2023-01-15T14:30:00Z"}"#
    );
}

#[test]
/// OA-R-002 — The serialized string shall have no fractional part when the nanosecond
/// component is zero. Otherwise it shall have exactly 3, 6 or 9 fractional digits, the
/// smallest of those counts that represents the value exactly.
fn it_v1_6_datetime_fraction_digits() {
    for (nanos, expected) in [
        (0, "2023-01-15T14:30:00Z"),
        (500_000_000, "2023-01-15T14:30:00.500Z"),
        (10_000_000, "2023-01-15T14:30:00.010Z"),
        (1_000_000, "2023-01-15T14:30:00.001Z"),
        (100_000, "2023-01-15T14:30:00.000100Z"),
        (1_000, "2023-01-15T14:30:00.000001Z"),
        (120_000, "2023-01-15T14:30:00.000120Z"),
        (1_230, "2023-01-15T14:30:00.000001230Z"),
        (1, "2023-01-15T14:30:00.000000001Z"),
        (123_456_789, "2023-01-15T14:30:00.123456789Z"),
    ] {
        assert_eq!(
            heartbeat_json(instant(BASE, nanos)),
            format!(r#"{{"currentTime":"{expected}"}}"#),
            "nanos {nanos}"
        );
    }

    // One half second before the epoch is second -1 plus 500 ms, not second 0 minus 500 ms.
    assert_eq!(
        heartbeat_json(instant(-1, 500_000_000)),
        r#"{"currentTime":"1969-12-31T23:59:59.500Z"}"#
    );
}

#[test]
/// OA-R-003 — Deserializing a date-time field of a v1.6 type shall accept exactly the
/// strings that the codegen date-time adapter accepts, and shall yield the equivalent
/// instant in UTC.
fn it_v1_6_datetime_accepts_codegen_adapter_forms() {
    for (form, second, nanos) in [
        ("2023-01-15T16:30:00+02:00", BASE, 0),
        ("2023-01-15T09:30:00-05:00", BASE, 0),
        ("2023-01-15T14:30:00-00:00", BASE, 0),
        ("2023-01-15T14:30:00+23:59", BASE - 86_340, 0),
        ("2023-01-15T14:30:00z", BASE, 0),
        ("2023-01-15t14:30:00Z", BASE, 0),
        ("2023-01-15 14:30:00Z", BASE, 0),
        ("2023-01-15T23:59:60Z", 1_673_827_199, 0),
        ("2023-01-15T10:00:60.5Z", BASE - 16_141, 500_000_000),
        ("2023-01-15T14:30:00.5Z", BASE, 500_000_000),
        ("2023-01-15T14:30:00.123456789999Z", BASE, 123_456_789),
    ] {
        let parsed = heartbeat(form).unwrap_or_else(|e| panic!("{form} rejected: {e}"));
        assert_eq!(parsed.current_time, instant(second, nanos), "{form}");
    }
}

#[test]
/// OA-R-004 — Deserializing a string that is not accepted under OA-R-003, or that has no
/// offset, shall fail with a deserialization error carrying a message that names the
/// cause of the failure, never a panic.
fn it_v1_6_datetime_rejects_non_rfc3339() {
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
        "2023-01-15T14:30:00",
        "2023-01-15T14:30:00+24:00",
        "2023-01-15T14:30:00-24:00",
        "2023-01-15T14:30:00+25:59",
        " 2023-01-15T14:30:00Z",
        "2023-01-15T14:30:00Z ",
        "\\t2023-01-15T14:30:00Z",
        "2023-01-15T14:30:00Z\\n",
    ] {
        let err = heartbeat(form).expect_err(form);
        assert_eq!(err.classify(), Category::Data, "{form}");
        let text = message(&err);
        assert!(!text.is_empty(), "{form}");
        assert!(!text.contains("invalid type"), "{form}: {text}");
        messages.push(text);
    }

    // A value that is well-shaped but invalid names a different cause.
    let month = heartbeat("2023-13-15T14:30:00Z").expect_err("month 13 is rejected");
    assert_eq!(month.classify(), Category::Data);
    messages.push(message(&month));

    messages.sort();
    messages.dedup();
    assert!(
        messages.len() > 2,
        "expected distinct messages for distinct causes: {messages:?}"
    );
}

#[test]
/// OA-R-005 — An optional date-time field of a v1.6 type shall be omitted from the
/// serialized output when absent.
fn it_v1_6_optional_absent_is_omitted() {
    let json = serde_json::to_string(&id_tag_info(None)).expect("serialization cannot fail");

    assert_eq!(json, r#"{"status":"Accepted"}"#);

    let present = serde_json::to_string(&id_tag_info(Some(instant(BASE, 0))))
        .expect("serialization cannot fail");
    assert_eq!(
        present,
        r#"{"expiryDate":"2023-01-15T14:30:00Z","status":"Accepted"}"#
    );
}

#[test]
/// OA-R-006 — An optional date-time field of a v1.6 type shall deserialize to an absent
/// value when the field is missing or is JSON `null`.
fn it_v1_6_optional_missing_or_null_is_none() {
    let missing: IdTagInfo =
        serde_json::from_str(r#"{"status":"Accepted"}"#).expect("a missing field is accepted");
    let null: IdTagInfo = serde_json::from_str(r#"{"expiryDate":null,"status":"Accepted"}"#)
        .expect("null is accepted");

    assert_eq!(missing, id_tag_info(None));
    assert_eq!(null, id_tag_info(None));
}

#[test]
/// OA-R-001 — Serializing an instant before year 0000 in UTC fails with a serialization
/// error (edge case "Parsing follows the codegen adapter rules").
fn it_v1_6_datetime_serialize_rejects_negative_year() {
    let before_year_zero = heartbeat("0000-01-01T00:00:00+01:00").expect("the string is valid");

    let err = serde_json::to_string(&before_year_zero)
        .expect_err("an instant before year 0000 cannot be RFC 3339");

    assert!(!err.to_string().is_empty());
}

#[test]
/// OA-R-003 — An optional date-time field accepts the same strings as a required one and
/// rejects the same non-RFC 3339 forms.
fn it_v1_6_optional_present_follows_adapter_rules() {
    let parsed: IdTagInfo =
        serde_json::from_str(r#"{"expiryDate":"2023-01-15T16:30:00+02:00","status":"Accepted"}"#)
            .expect("an offset is accepted");
    let rejected = serde_json::from_str::<IdTagInfo>(
        r#"{"expiryDate":"20230115T143000Z","status":"Accepted"}"#,
    )
    .expect_err("the basic format is rejected");

    assert_eq!(parsed, id_tag_info(Some(instant(BASE, 0))));
    assert_eq!(rejected.classify(), Category::Data);
}
