//! The time that limits a list of activities.

use jiff::{
    SignedDuration,
    Timestamp,
    civil::{DateTime, date},
};
use serde::{Serialize, Serializer};

/// The time a list of activities ends before or starts after.
///
/// You can make one from the time of an activity, or from any [`Timestamp`]. CKAN takes the seconds since 1970 here,
/// even though it returns a date and a time.
///
/// ```
/// use ckan::model::ActivityTime;
/// use jiff::{Timestamp, civil::date};
///
/// let of_activity = ActivityTime::from(date(2025, 1, 2).at(3, 4, 5, 250_000_000));
/// assert_eq!(serde_json::to_string(&of_activity)?, "1735787045.25");
/// let timestamp: Timestamp = "2025-01-02T04:04:05.25+01:00".parse()?;
/// assert_eq!(ActivityTime::from(timestamp), of_activity);
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// If a site's server doesn't run in UTC, it reads the time in its own time zone, so the limit is off by the hours
/// between the two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ActivityTime(SignedDuration);

// No derive can count from 1970.
impl From<DateTime> for ActivityTime {
    fn from(time: DateTime) -> ActivityTime {
        ActivityTime(time.duration_since(date(1970, 1, 1).at(0, 0, 0, 0)))
    }
}

// No derive can count from 1970.
impl From<Timestamp> for ActivityTime {
    fn from(time: Timestamp) -> ActivityTime {
        ActivityTime(time.as_duration())
    }
}

// No derive can write a duration as a number.
impl Serialize for ActivityTime {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_f64(self.0.as_secs_f64())
    }
}

#[cfg(test)]
mod tests {
    use crate::model::ActivityTime;
    use jiff::civil::DateTime;

    #[test]
    fn a_time_keeps_its_microseconds() {
        for (time, seconds) in [
            ("2026-12-24T16:00:25.587081", "1798128025.587081"),
            ("2026-12-24T16:00:24.000001", "1798128024.000001"),
            ("1969-12-31T23:59:59.5", "-0.5"),
            ("2025-01-02T03:04:05", "1735787045.0"),
        ] {
            let time: DateTime = time.parse().unwrap();
            assert_eq!(serde_json::to_string(&ActivityTime::from(time)).unwrap(), seconds);
        }
    }
}
