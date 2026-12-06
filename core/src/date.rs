//! Minimal date formatting without pulling in a date library.

/// Days since 1970-01-01 to (year, month, day). Algorithm by Howard Hinnant.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Format a Unix time (ms) as `YYYY-MM-DD HH:MM` in local time, given the
/// local offset east of UTC in minutes.
pub fn format_datetime(ms: i64, offset_minutes: i32) -> String {
    let secs = ms.div_euclid(1000) + offset_minutes as i64 * 60;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", rem / 3600, (rem % 3600) / 60)
}

/// `YYYY-MM-DD` only.
pub fn format_date(ms: i64, offset_minutes: i32) -> String {
    format_datetime(ms, offset_minutes)[..10].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_dates() {
        assert_eq!(format_datetime(0, 0), "1970-01-01 00:00");
        // 2026-12-06 10:30:00 UTC
        assert_eq!(format_datetime(1_796_553_000_000, 0), "2026-12-06 10:30");
        // CET is UTC+1
        assert_eq!(format_datetime(1_796_553_000_000, 60), "2026-12-06 11:30");
        assert_eq!(format_date(951_782_400_000, 0), "2000-02-29");
    }
}
