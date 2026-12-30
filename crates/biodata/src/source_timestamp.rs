//! Checked publisher timestamp text, kept exactly as written: RFC 3339 sections 5.6–5.7 with an
//! offset, or calendar and clock text whose publisher states no timezone.
use crate::{Error, PartialDate};
use std::{fmt, str::FromStr};

/// Checked RFC 3339 text preserving the source's offset and fractional precision.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SourceTimestampValue(Box<str>);

impl SourceTimestampValue {
    /// Borrow the exact checked source text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for SourceTimestampValue {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (date, rest) = calendar_day(value, 20)?;
        let (clock, offset) = match rest.strip_suffix(['Z', 'z']) {
            Some(clock) => (clock, 0),
            None => {
                let start = rest.len().checked_sub(6).ok_or(Error::DateInvalid)?;
                let (clock, zone) = (
                    rest.get(..start).ok_or(Error::DateInvalid)?,
                    rest.get(start..).ok_or(Error::DateInvalid)?,
                );
                (clock, zone_minutes(zone)?)
            }
        };
        let (hour, minute, second) = source_clock(clock)?;
        if second == 60 && !month_end_leap_minute(date, hour * 60 + minute - offset) {
            return Err(Error::DateInvalid);
        }
        Ok(Self(value.into()))
    }
}

impl fmt::Display for SourceTimestampValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

crate::text_value!(
    SourceTimestampValue,
    "SourceTimestampValue",
    concat!(
        r"^(?!0000)[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])[Tt]",
        r"([01][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)(\.[0-9]+)?",
        r"([Zz]|[+-]([01][0-9]|2[0-3]):[0-5][0-9])(?![\s\S])"
    ),
    concat!(
        "RFC 3339 source text preserving offset and precision. ",
        "The parser additionally validates the calendar day and UTC month-end position of leap seconds. ",
        "Years follow PartialDate's 0001–9999 range."
    )
);

/// Native calendar and clock text with no stated timezone.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SourceLocalTimestampValue(Box<str>);

impl SourceLocalTimestampValue {
    /// Borrow the unchanged native local timestamp.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for SourceLocalTimestampValue {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (_, clock) = calendar_day(value, 19)?;
        source_clock(clock)?;
        Ok(Self(value.into()))
    }
}

impl fmt::Display for SourceLocalTimestampValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

crate::text_value!(
    SourceLocalTimestampValue,
    "SourceLocalTimestampValue",
    concat!(
        r"^(?!0000)[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])[Tt]",
        r"([01][0-9]|2[0-3]):[0-5][0-9]:([0-5][0-9]|60)(\.[0-9]+)?(?![\s\S])"
    ),
    concat!(
        "Native source local timestamp preserving fractional precision without a timezone. ",
        "The parser additionally validates the calendar day; no UTC leap-second position is inferred."
    )
);

// The checked `yyyy-mm-dd` day before a `T` or `t`, and the text after it.
fn calendar_day(value: &str, shortest: usize) -> Result<(PartialDate, &str), Error> {
    if !value.is_ascii() || value.len() < shortest {
        return Err(Error::DateInvalid);
    }
    let (day, rest) = value.split_at_checked(10).ok_or(Error::DateInvalid)?;
    let rest = rest.strip_prefix(['T', 't']).ok_or(Error::DateInvalid)?;
    let date = day.parse::<PartialDate>().map_err(|_| Error::DateInvalid)?;
    Ok((date, rest))
}

// Signed minutes east of UTC from `+hh:mm` or `-hh:mm`.
fn zone_minutes(zone: &str) -> Result<i16, Error> {
    let (sign, zone) = match zone.split_at_checked(1) {
        Some(("+", zone)) => (1, zone),
        Some(("-", zone)) => (-1, zone),
        _ => return Err(Error::DateInvalid),
    };
    match zone.split_once(':') {
        Some((hours, minutes)) if hours.len() == 2 => {
            Ok(sign * (pair(hours, 23)? * 60 + pair(minutes, 59)?))
        }
        _ => Err(Error::DateInvalid),
    }
}

// Hour, minute and second of `hh:mm:ss` with an optional nonempty decimal fraction.
fn source_clock(clock: &str) -> Result<(i16, i16, i16), Error> {
    let (clock, fraction) = clock
        .split_once('.')
        .map_or((clock, None), |(c, f)| (c, Some(f)));
    if fraction.is_some_and(|f| f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit())) {
        return Err(Error::DateInvalid);
    }
    match clock.split(':').collect::<Vec<_>>().as_slice() {
        [hour, minute, second] if clock.len() == 8 => {
            Ok((pair(hour, 23)?, pair(minute, 59)?, pair(second, 60)?))
        }
        _ => Err(Error::DateInvalid),
    }
}

fn pair(value: &str, maximum: i16) -> Result<i16, Error> {
    if value.len() == 2
        && value.bytes().all(|b| b.is_ascii_digit())
        && let Ok(number) = value.parse::<i16>()
        && number <= maximum
    {
        return Ok(number);
    }
    Err(Error::DateInvalid)
}

// RFC 3339 places inserted seconds at a UTC month's final minute. This checks
// that position, without predicting or maintaining future leap announcements.
fn month_end_leap_minute(date: PartialDate, utc_minute: i16) -> bool {
    let Some(day) = date.day() else { return false };
    match utc_minute {
        -1 => day == 1,
        1439 => PartialDate::new(date.year(), date.month(), Some(day + 1)).is_err(),
        _ => false,
    }
}

/// Check an ISO calendar date or a calendar day followed by a checked clock (`T`, `t` or a space)
/// and optional time-zone offset (`Z`, `z` or `±HH:MM`), returning the day as written without
/// converting time zones.
pub(crate) fn checked_date_or_timestamp(value: &str) -> Option<PartialDate> {
    if let Ok(date) = value.parse::<PartialDate>() {
        return Some(date);
    }
    if !value.is_ascii() || value.len() < 19 {
        return None;
    }
    let (day, rest) = value.split_at_checked(10)?;
    let rest = rest.strip_prefix(['T', 't', ' '])?;
    let date = day.parse::<PartialDate>().ok()?;
    date.day()?;
    let has_zone = rest.ends_with(['Z', 'z'])
        || rest
            .len()
            .checked_sub(6)
            .and_then(|start| rest.as_bytes().get(start))
            .is_some_and(|&byte| byte == b'+' || byte == b'-');
    if has_zone {
        let (clock, offset) = match rest.strip_suffix(['Z', 'z']) {
            Some(clock) => (clock, 0),
            None => {
                let start = rest.len().checked_sub(6)?;
                (rest.get(..start)?, zone_minutes(rest.get(start..)?).ok()?)
            }
        };
        let (hour, minute, second) = source_clock(clock).ok()?;
        if second == 60 && !month_end_leap_minute(date, hour * 60 + minute - offset) {
            return None;
        }
    } else {
        source_clock(rest).ok()?;
    }
    Some(date)
}
