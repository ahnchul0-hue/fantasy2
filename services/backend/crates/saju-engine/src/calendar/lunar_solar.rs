//! Bidirectional lunar-solar calendar conversion.
//!
//! Provides `solar_to_lunar` and `lunar_to_solar` functions for converting
//! between Gregorian (solar) dates and Korean lunar calendar dates.
//! Handles leap months (윤달) correctly across the full 1940-2100 range.
//!
//! # Algorithm Design
//!
//! Each year in the lunar table stores `lunar_new_year_solar`, the solar date of
//! lunar month 1 day 1. This gives a precise per-year anchor, avoiding cumulative
//! drift from summing year totals. Conversion uses these anchors directly:
//!
//! - **lunar_to_solar**: Look up the anchor for the target year, walk months forward
//! - **solar_to_lunar**: Find the year whose anchor is closest (but not after) the
//!   target solar date, then walk months forward from the anchor

use chrono::{Datelike, NaiveDate};

use super::lunar_data::{get_lunar_year, LunarYearInfo, LUNAR_TABLE_END_YEAR, LUNAR_TABLE_START_YEAR};
use super::types::{LunarDate, SajuError};

/// Get the solar NaiveDate of lunar new year for a given year.
fn lunar_new_year_solar(year: i32) -> Result<NaiveDate, SajuError> {
    let info = get_lunar_year(year)?;
    let (m, d) = info.lunar_new_year_solar;
    NaiveDate::from_ymd_opt(year, m as u32, d as u32).ok_or_else(|| {
        SajuError::ConversionError(format!(
            "Invalid lunar new year solar date for {}: {}-{:02}",
            year, m, d
        ))
    })
}

/// Convert a solar (Gregorian) date to Korean lunar date.
///
/// # Algorithm
///
/// 1. Find the lunar year: scan years to find the one whose lunar new year solar date
///    is on or before the target, and whose next year's lunar new year is after the target
/// 2. Compute day offset from that year's lunar new year solar date
/// 3. Walk through months (including any leap month) to determine month and day
///
/// # Errors
///
/// Returns `SajuError::DateOutOfRange` if the solar date falls outside the
/// supported range (before lunar 1940-01-01's solar date or after 2100).
///
/// # Examples
///
/// ```
/// use chrono::NaiveDate;
/// use saju_engine::calendar::lunar_solar::solar_to_lunar;
///
/// // 설날 2024
/// let lunar = solar_to_lunar(NaiveDate::from_ymd_opt(2024, 2, 10).unwrap()).unwrap();
/// assert_eq!(lunar.year, 2024);
/// assert_eq!(lunar.month, 1);
/// assert_eq!(lunar.day, 1);
/// assert!(!lunar.is_leap_month);
/// ```
pub fn solar_to_lunar(solar_date: NaiveDate) -> Result<LunarDate, SajuError> {
    // Check if before the earliest supported date
    let first_ny = lunar_new_year_solar(LUNAR_TABLE_START_YEAR)?;
    if solar_date < first_ny {
        return Err(SajuError::DateOutOfRange {
            year: solar_date.year(),
        });
    }

    // Find the lunar year: the latest year whose lunar new year is <= solar_date
    let mut lunar_year = LUNAR_TABLE_START_YEAR;

    for y in LUNAR_TABLE_START_YEAR..=LUNAR_TABLE_END_YEAR {
        let ny = lunar_new_year_solar(y)?;
        if ny <= solar_date {
            lunar_year = y;
        } else {
            break;
        }
    }

    // Compute day offset from lunar new year
    let ny_solar = lunar_new_year_solar(lunar_year)?;
    let mut remaining = (solar_date - ny_solar).num_days() as u32;

    // Walk through months to find which month/day
    let year_info = get_lunar_year(lunar_year)?;
    let (month, is_leap) = find_month_in_year(&year_info, &mut remaining);

    Ok(LunarDate {
        year: lunar_year,
        month,
        day: (remaining + 1) as u8,
        is_leap_month: is_leap,
    })
}

/// Walk through months in a lunar year to find which month a day-offset falls in.
///
/// `remaining` is the 0-based day offset from the start of the lunar year.
/// It is mutated to reflect the day offset within the found month.
/// Returns `(month_number, is_leap_month)`.
fn find_month_in_year(year_info: &LunarYearInfo, remaining: &mut u32) -> (u8, bool) {
    for m in 1..=12u8 {
        let month_days = year_info.months[(m - 1) as usize] as u32;
        if *remaining < month_days {
            return (m, false);
        }
        *remaining -= month_days;

        // Check leap month immediately after this regular month
        if year_info.leap_month == m && year_info.leap_month_days > 0 {
            let leap_days = year_info.leap_month_days as u32;
            if *remaining < leap_days {
                return (m, true);
            }
            *remaining -= leap_days;
        }
    }

    // Fallback: remaining days are at the very end of the last month
    (12, false)
}

/// Convert a Korean lunar date to solar (Gregorian) date.
///
/// # Algorithm
///
/// 1. Look up the `lunar_new_year_solar` anchor for the given year
/// 2. Sum days for months 1 through (lunar_month - 1), including any leap months
/// 3. If `is_leap_month` is true, also add the regular month's days
/// 4. Add (lunar_day - 1) for the offset within the month
/// 5. Add total offset to the anchor solar date
///
/// # Errors
///
/// - `SajuError::DateOutOfRange` if the year is outside 1940-2100
/// - `SajuError::InvalidLunarDate` if the month or day is invalid
/// - `SajuError::LeapMonthNotFound` if `is_leap_month` is true but no leap month
///   exists for that month in that year
///
/// # Examples
///
/// ```
/// use chrono::NaiveDate;
/// use saju_engine::calendar::lunar_solar::lunar_to_solar;
/// use saju_engine::calendar::types::LunarDate;
///
/// let lunar = LunarDate { year: 2024, month: 1, day: 1, is_leap_month: false };
/// let solar = lunar_to_solar(&lunar).unwrap();
/// assert_eq!(solar, NaiveDate::from_ymd_opt(2024, 2, 10).unwrap());
/// ```
pub fn lunar_to_solar(lunar: &LunarDate) -> Result<NaiveDate, SajuError> {
    // Validate year range
    if lunar.year < LUNAR_TABLE_START_YEAR || lunar.year > LUNAR_TABLE_END_YEAR {
        return Err(SajuError::DateOutOfRange { year: lunar.year });
    }

    // Validate month range
    if lunar.month < 1 || lunar.month > 12 {
        return Err(SajuError::InvalidLunarDate {
            year: lunar.year,
            month: lunar.month,
            day: lunar.day,
        });
    }

    let year_info = get_lunar_year(lunar.year)?;

    // Validate leap month exists if claimed
    if lunar.is_leap_month && year_info.leap_month != lunar.month {
        return Err(SajuError::LeapMonthNotFound {
            year: lunar.year,
            month: lunar.month,
        });
    }

    // Validate day range
    let max_day = if lunar.is_leap_month {
        year_info.leap_month_days
    } else {
        year_info.months[(lunar.month - 1) as usize]
    };

    if lunar.day < 1 || lunar.day > max_day {
        return Err(SajuError::InvalidLunarDate {
            year: lunar.year,
            month: lunar.month,
            day: lunar.day,
        });
    }

    // Start from the lunar new year solar anchor
    let anchor = lunar_new_year_solar(lunar.year)?;
    let mut offset: i64 = 0;

    // Add months within the target year up to (lunar.month - 1)
    for m in 1..lunar.month {
        offset += year_info.months[(m - 1) as usize] as i64;
        // If there's a leap month after month m, include it
        if year_info.leap_month == m {
            offset += year_info.leap_month_days as i64;
        }
    }

    // If this date is in the leap month, add the regular month's days first
    if lunar.is_leap_month {
        offset += year_info.months[(lunar.month - 1) as usize] as i64;
    }

    // Add days within the current month (0-based offset)
    offset += (lunar.day - 1) as i64;

    anchor
        .checked_add_signed(chrono::Duration::days(offset))
        .ok_or_else(|| SajuError::ConversionError("Date overflow during conversion".into()))
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // Helper to create a solar date
    fn solar(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    // Helper to create a lunar date
    fn lunar(year: i32, month: u8, day: u8, is_leap: bool) -> LunarDate {
        LunarDate {
            year,
            month,
            day,
            is_leap_month: is_leap,
        }
    }

    // -----------------------------------------------------------------------
    // solar_to_lunar: 설날 (Lunar New Year) tests
    // -----------------------------------------------------------------------

    #[test]
    fn solar_to_lunar_seollal_2024() {
        let result = solar_to_lunar(solar(2024, 2, 10)).unwrap();
        assert_eq!(result, lunar(2024, 1, 1, false));
    }

    #[test]
    fn solar_to_lunar_seollal_2025() {
        let result = solar_to_lunar(solar(2025, 1, 29)).unwrap();
        assert_eq!(result, lunar(2025, 1, 1, false));
    }

    #[test]
    fn solar_to_lunar_seollal_2023() {
        let result = solar_to_lunar(solar(2023, 1, 22)).unwrap();
        assert_eq!(result, lunar(2023, 1, 1, false));
    }

    #[test]
    fn solar_to_lunar_seollal_2020() {
        let result = solar_to_lunar(solar(2020, 1, 25)).unwrap();
        assert_eq!(result, lunar(2020, 1, 1, false));
    }

    #[test]
    fn solar_to_lunar_seollal_2021() {
        let result = solar_to_lunar(solar(2021, 2, 12)).unwrap();
        assert_eq!(result, lunar(2021, 1, 1, false));
    }

    #[test]
    fn solar_to_lunar_seollal_2022() {
        let result = solar_to_lunar(solar(2022, 2, 1)).unwrap();
        assert_eq!(result, lunar(2022, 1, 1, false));
    }

    #[test]
    fn solar_to_lunar_epoch() {
        let result = solar_to_lunar(solar(1940, 2, 8)).unwrap();
        assert_eq!(result, lunar(1940, 1, 1, false));
    }

    // -----------------------------------------------------------------------
    // solar_to_lunar: error cases
    // -----------------------------------------------------------------------

    #[test]
    fn solar_to_lunar_before_epoch_returns_error() {
        let result = solar_to_lunar(solar(1940, 2, 7));
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SajuError::DateOutOfRange { .. }
        ));
    }

    #[test]
    fn solar_to_lunar_year_1939_returns_error() {
        let result = solar_to_lunar(solar(1939, 12, 31));
        assert!(result.is_err());
    }

    // -----------------------------------------------------------------------
    // lunar_to_solar: 설날 tests
    // -----------------------------------------------------------------------

    #[test]
    fn lunar_to_solar_seollal_2024() {
        let result = lunar_to_solar(&lunar(2024, 1, 1, false)).unwrap();
        assert_eq!(result, solar(2024, 2, 10));
    }

    #[test]
    fn lunar_to_solar_seollal_2025() {
        let result = lunar_to_solar(&lunar(2025, 1, 1, false)).unwrap();
        assert_eq!(result, solar(2025, 1, 29));
    }

    #[test]
    fn lunar_to_solar_seollal_2023() {
        let result = lunar_to_solar(&lunar(2023, 1, 1, false)).unwrap();
        assert_eq!(result, solar(2023, 1, 22));
    }

    #[test]
    fn lunar_to_solar_epoch() {
        let result = lunar_to_solar(&lunar(1940, 1, 1, false)).unwrap();
        assert_eq!(result, solar(1940, 2, 8));
    }

    // -----------------------------------------------------------------------
    // lunar_to_solar: error cases
    // -----------------------------------------------------------------------

    #[test]
    fn lunar_to_solar_year_out_of_range_low() {
        let result = lunar_to_solar(&lunar(1939, 1, 1, false));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::DateOutOfRange { .. }
        ));
    }

    #[test]
    fn lunar_to_solar_year_out_of_range_high() {
        let result = lunar_to_solar(&lunar(2101, 1, 1, false));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::DateOutOfRange { .. }
        ));
    }

    #[test]
    fn lunar_to_solar_invalid_month_zero() {
        let result = lunar_to_solar(&lunar(2024, 0, 1, false));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::InvalidLunarDate { .. }
        ));
    }

    #[test]
    fn lunar_to_solar_invalid_month_13() {
        let result = lunar_to_solar(&lunar(2024, 13, 1, false));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::InvalidLunarDate { .. }
        ));
    }

    #[test]
    fn lunar_to_solar_invalid_day_zero() {
        let result = lunar_to_solar(&lunar(2024, 1, 0, false));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::InvalidLunarDate { .. }
        ));
    }

    #[test]
    fn lunar_to_solar_day_exceeds_month_length() {
        let result = lunar_to_solar(&lunar(2024, 1, 31, false));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::InvalidLunarDate { .. }
        ));
    }

    #[test]
    fn lunar_to_solar_leap_month_not_found() {
        // 2024 has no leap month
        let result = lunar_to_solar(&lunar(2024, 1, 1, true));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::LeapMonthNotFound { .. }
        ));
    }
}
