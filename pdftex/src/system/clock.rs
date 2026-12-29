//! The date and the time.
//!
//! The date and the time for TeX, after `get_date_and_time` of TeX Live's
//! texmfmp.c. The Rust library knows no time zones, so all of it is Greenwich
//! time, where TeX Live gives the local time.

use std::time::{SystemTime, UNIX_EPOCH};

/// Now, in seconds since 1970, or `SOURCE_DATE_EPOCH` if it is set, so that a
/// job can be repeated.
pub(crate) fn start_of_job() -> u64 {
    match std::env::var("SOURCE_DATE_EPOCH") {
        Ok(epoch) => epoch.parse().unwrap_or_else(|_| {
            eprintln!("fatal: invalid epoch-seconds-timezone value for environment variable $SOURCE_DATE_EPOCH: {epoch}.");
            std::process::exit(1)
        }),
        Err(_) => now(),
    }
}

pub(crate) fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs())
}

/// Year, month and day of a time, by Howard Hinnant's algorithm.
pub(crate) fn date(seconds: u64) -> (i32, i32, i32) {
    let z = (seconds / 86400) as i64 + 719468;
    let (era, day_of_era) = (z.div_euclid(146097), z.rem_euclid(146097));
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36524 - day_of_era / 146096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let m = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * m + 2) / 5 + 1;
    let month = if m < 10 { m + 3 } else { m - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year as i32, month as i32, day as i32)
}

/// Minutes since midnight, day, month and year, for `\time`, `\day`, `\month`
/// and `\year`. As in TeX Live, `SOURCE_DATE_EPOCH` counts here only when
/// `FORCE_SOURCE_DATE` is 1.
pub(crate) fn date_and_time() -> (i32, i32, i32, i32) {
    let forced = std::env::var_os("FORCE_SOURCE_DATE").is_some_and(|v| v == "1");
    let seconds = if forced { start_of_job() } else { now() };
    let (year, month, day) = date(seconds);
    ((seconds % 86400 / 60) as i32, day, month, year)
}
