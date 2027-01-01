//! Preserve the UTC text formats used in SQLite and exported snapshots.
use time::{macros::format_description, OffsetDateTime};

pub fn now_millis() -> String {
    OffsetDateTime::now_utc()
        .format(format_description!(
            "[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:3]Z"
        ))
        .expect("UTC timestamp with millisecond precision")
}

pub fn now_nanos() -> String {
    OffsetDateTime::now_utc()
        .format(format_description!(
            "[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:9]Z"
        ))
        .expect("UTC timestamp with nanosecond precision")
}
