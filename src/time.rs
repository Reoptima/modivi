//! Time for every module: now, when a file changed, and calendar dates (Howard Hinnant's algorithms), all in UTC.
//! The formats differ from file to file (the launcher's, CurseForge's, crash reports'), so each module reads its
//! own and only the arithmetic is here.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// A moment as seconds since 1970 (0 for one before).
pub fn secs(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Seconds since 1970.
pub fn now() -> u64 {
    secs(SystemTime::now())
}

/// Milliseconds since 1970.
pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// When a file last changed, in seconds since 1970; None when that cannot be read (no such file).
pub fn modified(path: &Path) -> Option<u64> {
    std::fs::metadata(path).ok()?.modified().ok().map(secs)
}

/// `modified`, or 0.
pub fn mtime(path: &Path) -> u64 {
    modified(path).unwrap_or(0)
}

/// Days since 1970 of a calendar date.
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// Seconds since 1970 -> [year, month, day, hour, minute, second].
pub fn civil(secs: i64) -> [i64; 6] {
    let (z, s) = (secs.div_euclid(86400) + 719_468, secs.rem_euclid(86400));
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    [yoe + era * 400 + i64::from(m <= 2), m, d, s / 3600, s % 3600 / 60, s % 60]
}

/// Digits only, as a number: `s[from..to]`.
fn num(s: &str, from: usize, to: usize) -> Option<i64> {
    s.get(from..to).filter(|t| t.bytes().all(|c| c.is_ascii_digit())).and_then(|t| t.parse().ok())
}

/// "2026-11-12…" -> days since 1970. Whatever follows the date is not looked at.
pub fn day_of(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.get(4) != Some(&b'-') || b.get(7) != Some(&b'-') {
        return None;
    }
    let (y, m, d) = (num(s, 0, 4)?, num(s, 5, 7)?, num(s, 8, 10)?);
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then(|| days(y, m, d))
}

/// "2026-11-12T01:12:30…" (or with a space for the T) -> seconds since 1970, as if it were UTC. Whatever follows
/// the seconds (a fraction, a time zone) is the caller's.
pub fn secs_of(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.get(13) != Some(&b':') || b.get(16) != Some(&b':') || !matches!(b.get(10), Some(b'T' | b't' | b' ')) {
        return None;
    }
    let (h, mi, sec) = (num(s, 11, 13)?, num(s, 14, 16)?, num(s, 17, 19)?);
    Some(day_of(s)? * 86400 + h * 3600 + mi * 60 + sec)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar() {
        assert_eq!(civil(0), [1970, 1, 1, 0, 0, 0]);
        assert_eq!(civil(-1), [1969, 12, 31, 23, 59, 59]);
        // Every day of four centuries goes there and back, leap days and all.
        for d in -146_097..146_097 {
            let [y, m, day, ..] = civil(d * 86400);
            assert_eq!(days(y, m, day), d);
        }
        assert_eq!(civil(951_868_799), [2000, 2, 29, 23, 59, 59]);
        assert_eq!(day_of("2026-11-14T10:00:00.5Z"), Some(20_771));
        assert_eq!(day_of("2000-03-01"), Some(11_017));
        assert_eq!(secs_of("2026-11-02 19:07:34"), secs_of("2026-11-02T19:07:34.25Z"));
        assert_eq!(civil(secs_of("2026-11-02 19:07:34").unwrap()), [2026, 11, 2, 19, 7, 34]);
        assert_eq!(secs_of("0001-01-01T00:00:00").map(|s| s < 0), Some(true));
        for bad in ["", "2026-13-01", "2026-11-32", "2026/11/02", "+026-11-02", "2026-11-02T19:07", "2026-11-02X19:07:34", "2026-11-02 19:0x:34"] {
            assert!(secs_of(bad).is_none(), "{bad}");
        }
        assert_eq!(day_of("2026-13-01"), None);
    }
}
