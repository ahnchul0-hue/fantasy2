//! Historical Korean timezone handling for 사주 calculations.
//!
//! Korean timezone history relevant to our 1940-2100 range:
//!
//! | Period                    | Name | UTC Offset |
//! |---------------------------|------|------------|
//! | 1912-01-01 ~ 1954-03-20  | JST  | +9:00      |
//! | 1954-03-21 ~ 1961-08-09  | KST  | +8:30      |
//! | 1961-08-10 ~ present     | KST  | +9:00      |
//!
//! For saju calculation: we use the birth's LOCAL clock time directly.
//! Timezone is needed primarily for:
//! 1. Documenting which timezone was in effect (for the SajuResult)
//! 2. Adjusting 절기 comparison when 절기 data is stored in modern KST
//!    but birth occurred during +8:30 period
//!
//! The 절기 data in SOLAR_TERMS_TABLE is stored in KST (UTC+9).
//! For births during 1954-03-21 ~ 1961-08-09 (UTC+8:30 period),
//! the user's clock time was 30 minutes behind KST.
//! This means: to compare against 절기 boundaries stored in KST,
//! we need to add 30 minutes to the user's birth time.

use chrono::NaiveDate;

/// Korean historical timezone periods (relevant for 1940-2100 range).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KoreanTimezone {
    /// 1912-01-01 ~ 1954-03-20: Japanese Standard Time UTC+9:00
    Jst,
    /// 1954-03-21 ~ 1961-08-09: Korean Standard Time UTC+8:30
    Kst830,
    /// 1961-08-10 ~ present: Korean Standard Time UTC+9:00
    Kst900,
}

impl KoreanTimezone {
    /// Determine which timezone was in effect for a given solar date.
    pub fn for_date(date: NaiveDate) -> Self {
        let transition_1954 = NaiveDate::from_ymd_opt(1954, 3, 21).unwrap();
        let transition_1961 = NaiveDate::from_ymd_opt(1961, 8, 10).unwrap();

        if date < transition_1954 {
            KoreanTimezone::Jst
        } else if date < transition_1961 {
            KoreanTimezone::Kst830
        } else {
            KoreanTimezone::Kst900
        }
    }

    /// UTC offset description string.
    pub fn description(&self) -> &'static str {
        match self {
            KoreanTimezone::Jst => "JST(UTC+9)",
            KoreanTimezone::Kst830 => "KST(UTC+8:30)",
            KoreanTimezone::Kst900 => "KST(UTC+9)",
        }
    }

    /// Minutes to add to convert user's local time to KST (UTC+9) equivalent.
    /// This is used when comparing against 절기 data stored in KST.
    ///
    /// JST (+9:00): 0 minutes (same as modern KST)
    /// KST +8:30:   +30 minutes (user's clock was 30 min behind KST)
    /// KST +9:00:   0 minutes
    pub fn minutes_to_kst(&self) -> i32 {
        match self {
            KoreanTimezone::Jst => 0,
            KoreanTimezone::Kst830 => 30,
            KoreanTimezone::Kst900 => 0,
        }
    }
}

/// Adjust birth time to KST-equivalent for 절기 comparison.
/// Returns (adjusted_date, adjusted_hour, adjusted_minute).
///
/// Only affects births during 1954-03-21 ~ 1961-08-09 period.
pub fn adjust_to_kst_for_solar_terms(
    date: NaiveDate,
    hour: u8,
    minute: u8,
) -> (NaiveDate, u8, u8) {
    let tz = KoreanTimezone::for_date(date);
    let offset = tz.minutes_to_kst();

    if offset == 0 {
        return (date, hour, minute);
    }

    let total_minutes = hour as i32 * 60 + minute as i32 + offset;
    let adjusted_hour = (total_minutes / 60) % 24;
    let adjusted_minute = total_minutes % 60;
    let day_overflow = total_minutes / (24 * 60);

    let adjusted_date = if day_overflow > 0 {
        date.checked_add_signed(chrono::Duration::days(day_overflow as i64))
            .unwrap_or(date)
    } else {
        date
    };

    (adjusted_date, adjusted_hour as u8, adjusted_minute as u8)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // --- KoreanTimezone::for_date tests ---

    #[test]
    fn timezone_jst_1944() {
        let date = NaiveDate::from_ymd_opt(1944, 1, 1).unwrap();
        assert_eq!(KoreanTimezone::for_date(date), KoreanTimezone::Jst);
    }

    #[test]
    fn timezone_jst_1940() {
        let date = NaiveDate::from_ymd_opt(1940, 6, 15).unwrap();
        assert_eq!(KoreanTimezone::for_date(date), KoreanTimezone::Jst);
    }

    #[test]
    fn timezone_jst_last_day() {
        // 1954-03-20 is still JST
        let date = NaiveDate::from_ymd_opt(1954, 3, 20).unwrap();
        assert_eq!(KoreanTimezone::for_date(date), KoreanTimezone::Jst);
    }

    #[test]
    fn timezone_kst830_first_day() {
        // 1954-03-21 is KST+8:30
        let date = NaiveDate::from_ymd_opt(1954, 3, 21).unwrap();
        assert_eq!(KoreanTimezone::for_date(date), KoreanTimezone::Kst830);
    }

    #[test]
    fn timezone_kst830_1955() {
        let date = NaiveDate::from_ymd_opt(1955, 6, 15).unwrap();
        assert_eq!(KoreanTimezone::for_date(date), KoreanTimezone::Kst830);
    }

    #[test]
    fn timezone_kst830_last_day() {
        // 1961-08-09 is still KST+8:30
        let date = NaiveDate::from_ymd_opt(1961, 8, 9).unwrap();
        assert_eq!(KoreanTimezone::for_date(date), KoreanTimezone::Kst830);
    }

    #[test]
    fn timezone_kst900_first_day() {
        // 1961-08-10 is KST+9:00
        let date = NaiveDate::from_ymd_opt(1961, 8, 10).unwrap();
        assert_eq!(KoreanTimezone::for_date(date), KoreanTimezone::Kst900);
    }

    #[test]
    fn timezone_kst900_1962() {
        let date = NaiveDate::from_ymd_opt(1962, 1, 1).unwrap();
        assert_eq!(KoreanTimezone::for_date(date), KoreanTimezone::Kst900);
    }

    #[test]
    fn timezone_kst900_2024() {
        let date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        assert_eq!(KoreanTimezone::for_date(date), KoreanTimezone::Kst900);
    }

    #[test]
    fn timezone_kst900_2100() {
        let date = NaiveDate::from_ymd_opt(2100, 12, 31).unwrap();
        assert_eq!(KoreanTimezone::for_date(date), KoreanTimezone::Kst900);
    }

    // --- description tests ---

    #[test]
    fn timezone_descriptions() {
        assert_eq!(KoreanTimezone::Jst.description(), "JST(UTC+9)");
        assert_eq!(KoreanTimezone::Kst830.description(), "KST(UTC+8:30)");
        assert_eq!(KoreanTimezone::Kst900.description(), "KST(UTC+9)");
    }

    // --- minutes_to_kst tests ---

    #[test]
    fn minutes_to_kst_values() {
        assert_eq!(KoreanTimezone::Jst.minutes_to_kst(), 0);
        assert_eq!(KoreanTimezone::Kst830.minutes_to_kst(), 30);
        assert_eq!(KoreanTimezone::Kst900.minutes_to_kst(), 0);
    }

    // --- adjust_to_kst_for_solar_terms tests ---

    #[test]
    fn adjust_kst830_normal() {
        // 1955-06-15 10:30 -> +30min -> 11:00
        let (d, h, m) = adjust_to_kst_for_solar_terms(
            NaiveDate::from_ymd_opt(1955, 6, 15).unwrap(),
            10,
            30,
        );
        assert_eq!(d, NaiveDate::from_ymd_opt(1955, 6, 15).unwrap());
        assert_eq!(h, 11);
        assert_eq!(m, 0);
    }

    #[test]
    fn adjust_kst900_no_change() {
        // 2024-01-01 10:30 -> no change
        let (d, h, m) = adjust_to_kst_for_solar_terms(
            NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            10,
            30,
        );
        assert_eq!(d, NaiveDate::from_ymd_opt(2024, 1, 1).unwrap());
        assert_eq!(h, 10);
        assert_eq!(m, 30);
    }

    #[test]
    fn adjust_jst_no_change() {
        // 1944-01-15 10:30 -> no change
        let (d, h, m) = adjust_to_kst_for_solar_terms(
            NaiveDate::from_ymd_opt(1944, 1, 15).unwrap(),
            10,
            30,
        );
        assert_eq!(d, NaiveDate::from_ymd_opt(1944, 1, 15).unwrap());
        assert_eq!(h, 10);
        assert_eq!(m, 30);
    }

    #[test]
    fn adjust_kst830_day_rollover() {
        // 1955-12-31 23:45 -> +30min -> 1956-01-01 00:15
        let (d, h, m) = adjust_to_kst_for_solar_terms(
            NaiveDate::from_ymd_opt(1955, 12, 31).unwrap(),
            23,
            45,
        );
        assert_eq!(d, NaiveDate::from_ymd_opt(1956, 1, 1).unwrap());
        assert_eq!(h, 0);
        assert_eq!(m, 15);
    }

    #[test]
    fn adjust_kst830_hour_rollover() {
        // 1955-06-15 23:00 -> +30min -> 23:30 (no day rollover)
        let (d, h, m) = adjust_to_kst_for_solar_terms(
            NaiveDate::from_ymd_opt(1955, 6, 15).unwrap(),
            23,
            0,
        );
        assert_eq!(d, NaiveDate::from_ymd_opt(1955, 6, 15).unwrap());
        assert_eq!(h, 23);
        assert_eq!(m, 30);
    }

    #[test]
    fn adjust_kst830_minute_boundary() {
        // 1955-06-15 00:30 -> +30min -> 01:00
        let (d, h, m) = adjust_to_kst_for_solar_terms(
            NaiveDate::from_ymd_opt(1955, 6, 15).unwrap(),
            0,
            30,
        );
        assert_eq!(d, NaiveDate::from_ymd_opt(1955, 6, 15).unwrap());
        assert_eq!(h, 1);
        assert_eq!(m, 0);
    }

    #[test]
    fn adjust_kst830_zero_time() {
        // 1955-06-15 00:00 -> +30min -> 00:30
        let (d, h, m) = adjust_to_kst_for_solar_terms(
            NaiveDate::from_ymd_opt(1955, 6, 15).unwrap(),
            0,
            0,
        );
        assert_eq!(d, NaiveDate::from_ymd_opt(1955, 6, 15).unwrap());
        assert_eq!(h, 0);
        assert_eq!(m, 30);
    }

    #[test]
    fn adjust_kst830_month_rollover() {
        // 1955-01-31 23:45 -> +30min -> 1955-02-01 00:15
        let (d, h, m) = adjust_to_kst_for_solar_terms(
            NaiveDate::from_ymd_opt(1955, 1, 31).unwrap(),
            23,
            45,
        );
        assert_eq!(d, NaiveDate::from_ymd_opt(1955, 2, 1).unwrap());
        assert_eq!(h, 0);
        assert_eq!(m, 15);
    }
}
