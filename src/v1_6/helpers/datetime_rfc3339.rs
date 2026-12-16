//! RFC 3339 date-time adapter for the v1.6 types, specified by OA-R-001..006.
//!
//! Parsing follows the codegen adapter. It is copied, not shared, because the protocol
//! versions are separate type sets. Serialization keeps the sub-second part.

use core::fmt;

use jiff::Timestamp;
use serde::{Deserialize, Deserializer, Serializer};

/// Unix second of `0000-01-01T00:00:00Z`, the first instant RFC 3339 can express.
const YEAR_ZERO_SECOND: i64 = -62_167_219_200;

/// Longest fraction `jiff` accepts, in digits.
const MAX_FRACTION_DIGITS: usize = 9;

/// Why a string is not accepted or an instant cannot be written.
enum Error {
    Shape {
        position: usize,
        expected: &'static str,
    },
    Parse(jiff::Error),
    Range,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Shape { position, expected } => {
                write!(
                    f,
                    "not an RFC 3339 date-time: expected {expected} at byte {position}"
                )
            }
            Error::Parse(e) => e.fmt(f),
            Error::Range => f.write_str("instant is before year 0000 and has no RFC 3339 form"),
        }
    }
}

fn digits(
    bytes: &[u8],
    start: usize,
    count: usize,
    expected: &'static str,
) -> Result<usize, Error> {
    for position in start..start + count {
        if !bytes.get(position).is_some_and(u8::is_ascii_digit) {
            return Err(Error::Shape { position, expected });
        }
    }
    Ok(start + count)
}

fn literal(
    bytes: &[u8],
    position: usize,
    accepted: &[u8],
    expected: &'static str,
) -> Result<usize, Error> {
    match bytes.get(position) {
        Some(b) if accepted.contains(b) => Ok(position + 1),
        _ => Err(Error::Shape { position, expected }),
    }
}

/// Checks that `input` is a strict RFC 3339 date-time and returns the byte range of the
/// fractional digits, empty when there is none.
fn check_shape(input: &str) -> Result<core::ops::Range<usize>, Error> {
    let bytes = input.as_bytes();
    let mut pos = digits(bytes, 0, 4, "a year of 4 digits")?;
    pos = literal(bytes, pos, b"-", "'-'")?;
    pos = digits(bytes, pos, 2, "a month of 2 digits")?;
    pos = literal(bytes, pos, b"-", "'-'")?;
    pos = digits(bytes, pos, 2, "a day of 2 digits")?;
    pos = literal(bytes, pos, b"Tt ", "'T', 't' or a space")?;
    pos = digits(bytes, pos, 2, "an hour of 2 digits")?;
    pos = literal(bytes, pos, b":", "':'")?;
    pos = digits(bytes, pos, 2, "a minute of 2 digits")?;
    pos = literal(bytes, pos, b":", "':'")?;
    pos = digits(bytes, pos, 2, "a second of 2 digits")?;

    let mut fraction = pos..pos;
    if bytes.get(pos) == Some(&b'.') {
        let start = pos + 1;
        let mut end = start;
        while bytes.get(end).is_some_and(u8::is_ascii_digit) {
            end += 1;
        }
        if end == start {
            return Err(Error::Shape {
                position: start,
                expected: "at least one fraction digit",
            });
        }
        fraction = start..end;
        pos = end;
    }

    match bytes.get(pos) {
        Some(b'Z' | b'z') => pos += 1,
        Some(b'+' | b'-') => {
            let hour = pos + 1;
            pos = digits(bytes, hour, 2, "an offset hour of 2 digits")?;
            // RFC 3339 limits the offset hour to 00 to 23. jiff reads up to 25.
            if &bytes[hour..pos] > b"23".as_slice() {
                return Err(Error::Shape {
                    position: hour,
                    expected: "an offset hour from 00 to 23",
                });
            }
            pos = literal(bytes, pos, b":", "':' in the offset")?;
            pos = digits(bytes, pos, 2, "an offset minute of 2 digits")?;
        }
        _ => {
            return Err(Error::Shape {
                position: pos,
                expected: "a UTC offset ('Z' or '+HH:MM')",
            })
        }
    }
    if pos != bytes.len() {
        return Err(Error::Shape {
            position: pos,
            expected: "end of input",
        });
    }
    Ok(fraction)
}

fn parse(input: &str) -> Result<Timestamp, Error> {
    let fraction = check_shape(input)?;
    let parsed = if fraction.len() > MAX_FRACTION_DIGITS {
        let keep = fraction.start + MAX_FRACTION_DIGITS;
        let mut truncated = String::with_capacity(input.len());
        truncated.push_str(&input[..keep]);
        truncated.push_str(&input[fraction.end..]);
        truncated.parse::<Timestamp>()
    } else {
        input.parse::<Timestamp>()
    };
    parsed.map_err(Error::Parse)
}

/// Writes `date` with the fraction that crate version 4 printed: none for zero
/// nanoseconds, otherwise 3, 6 or 9 digits, the fewest that are exact. The second is
/// floored, so an instant before 1970 keeps a non-negative fraction.
fn format(date: &Timestamp) -> Result<String, Error> {
    let nanos = date.subsec_nanosecond();
    let second = date.as_second() + i64::from(nanos.div_euclid(1_000_000_000));
    let nanos = nanos.rem_euclid(1_000_000_000);
    if second < YEAR_ZERO_SECOND {
        return Err(Error::Range);
    }
    let fraction = if nanos == 0 {
        String::new()
    } else if nanos % 1_000_000 == 0 {
        format!(".{:03}", nanos / 1_000_000)
    } else if nanos % 1_000 == 0 {
        format!(".{:06}", nanos / 1_000)
    } else {
        format!(".{nanos:09}")
    };
    let floored = Timestamp::from_second(second).map_err(Error::Parse)?;
    let text = floored.to_string();
    let seconds = text.strip_suffix('Z').unwrap_or(&text);
    Ok(format!("{seconds}{fraction}Z"))
}

pub fn serialize<S>(date: &Timestamp, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let text = format(date).map_err(serde::ser::Error::custom)?;
    serializer.serialize_str(&text)
}

pub fn deserialize<'de, D>(deserializer: D) -> Result<Timestamp, D::Error>
where
    D: Deserializer<'de>,
{
    let s: String = Deserialize::deserialize(deserializer)?;
    parse(&s).map_err(serde::de::Error::custom)
}

pub mod option {
    use jiff::Timestamp;
    use serde::{self, Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(date: &Option<Timestamp>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match date {
            Some(dt) => {
                let text = super::format(dt).map_err(serde::ser::Error::custom)?;
                serializer.serialize_str(&text)
            }
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<Timestamp>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let opt = Option::<String>::deserialize(deserializer)?;
        match opt {
            Some(s) => super::parse(&s).map(Some).map_err(serde::de::Error::custom),
            None => Ok(None),
        }
    }
}
