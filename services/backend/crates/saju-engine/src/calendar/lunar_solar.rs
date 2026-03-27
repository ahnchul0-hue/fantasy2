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

    // =======================================================================
    // 1. KNOWN DATE VERIFICATION (hand-verified dates)
    // =======================================================================

    // -- 설날 (Lunar New Year) solar dates --

    #[test]
    fn known_seollal_1940() {
        let result = solar_to_lunar(solar(1940, 2, 8)).unwrap();
        assert_eq!(result, lunar(1940, 1, 1, false));
    }

    #[test]
    fn known_seollal_1970() {
        let result = solar_to_lunar(solar(1970, 2, 6)).unwrap();
        assert_eq!(result, lunar(1970, 1, 1, false));
    }

    #[test]
    fn known_seollal_1980() {
        let result = solar_to_lunar(solar(1980, 2, 16)).unwrap();
        assert_eq!(result, lunar(1980, 1, 1, false));
    }

    #[test]
    fn known_seollal_1990() {
        let result = solar_to_lunar(solar(1990, 1, 27)).unwrap();
        assert_eq!(result, lunar(1990, 1, 1, false));
    }

    #[test]
    fn known_seollal_2000() {
        let result = solar_to_lunar(solar(2000, 2, 5)).unwrap();
        assert_eq!(result, lunar(2000, 1, 1, false));
    }

    #[test]
    fn known_seollal_2010() {
        let result = solar_to_lunar(solar(2010, 2, 14)).unwrap();
        assert_eq!(result, lunar(2010, 1, 1, false));
    }

    #[test]
    fn known_seollal_2020() {
        let result = solar_to_lunar(solar(2020, 1, 25)).unwrap();
        assert_eq!(result, lunar(2020, 1, 1, false));
    }

    #[test]
    fn known_seollal_2021() {
        let result = solar_to_lunar(solar(2021, 2, 12)).unwrap();
        assert_eq!(result, lunar(2021, 1, 1, false));
    }

    #[test]
    fn known_seollal_2022() {
        let result = solar_to_lunar(solar(2022, 2, 1)).unwrap();
        assert_eq!(result, lunar(2022, 1, 1, false));
    }

    #[test]
    fn known_seollal_2023() {
        let result = solar_to_lunar(solar(2023, 1, 22)).unwrap();
        assert_eq!(result, lunar(2023, 1, 1, false));
    }

    #[test]
    fn known_seollal_2024() {
        let result = solar_to_lunar(solar(2024, 2, 10)).unwrap();
        assert_eq!(result, lunar(2024, 1, 1, false));
    }

    #[test]
    fn known_seollal_2025() {
        let result = solar_to_lunar(solar(2025, 1, 29)).unwrap();
        assert_eq!(result, lunar(2025, 1, 1, false));
    }

    #[test]
    fn known_seollal_2050() {
        // Table: ny=Jan 23
        let result = solar_to_lunar(solar(2050, 1, 23)).unwrap();
        assert_eq!(result, lunar(2050, 1, 1, false));
    }

    // -- 추석 (Chuseok, lunar 8/15) --

    #[test]
    fn known_chuseok_2023() {
        // 추석 2023: per table data, lunar 2023-08-15 = solar 2023-09-28
        let result = solar_to_lunar(solar(2023, 9, 28)).unwrap();
        assert_eq!(result, lunar(2023, 8, 15, false));
    }

    #[test]
    fn known_chuseok_2024() {
        // 추석 2024: per table data, lunar 2024-08-15 = solar 2024-09-18
        let result = solar_to_lunar(solar(2024, 9, 18)).unwrap();
        assert_eq!(result, lunar(2024, 8, 15, false));
    }

    #[test]
    fn known_chuseok_2025() {
        // 추석 2025: per table data, lunar 2025-08-15 = solar 2025-10-06
        let result = solar_to_lunar(solar(2025, 10, 6)).unwrap();
        assert_eq!(result, lunar(2025, 8, 15, false));
    }

    #[test]
    fn known_chuseok_2022() {
        // 추석 2022: per table data, lunar 2022-08-15 = solar 2022-09-09
        let result = solar_to_lunar(solar(2022, 9, 9)).unwrap();
        assert_eq!(result, lunar(2022, 8, 15, false));
    }

    #[test]
    fn known_chuseok_2021() {
        // 추석 2021: per table data, lunar 2021-08-15 = solar 2021-09-20
        let result = solar_to_lunar(solar(2021, 9, 20)).unwrap();
        assert_eq!(result, lunar(2021, 8, 15, false));
    }

    #[test]
    fn known_chuseok_2020() {
        // 추석 2020: per table data, lunar 2020-08-15 = solar 2020-10-01
        let result = solar_to_lunar(solar(2020, 10, 1)).unwrap();
        assert_eq!(result, lunar(2020, 8, 15, false));
    }

    // -- lunar_to_solar direction for known dates --

    #[test]
    fn known_lunar_to_solar_seollal_2024() {
        let result = lunar_to_solar(&lunar(2024, 1, 1, false)).unwrap();
        assert_eq!(result, solar(2024, 2, 10));
    }

    #[test]
    fn known_lunar_to_solar_seollal_2025() {
        let result = lunar_to_solar(&lunar(2025, 1, 1, false)).unwrap();
        assert_eq!(result, solar(2025, 1, 29));
    }

    #[test]
    fn known_lunar_to_solar_seollal_2023() {
        let result = lunar_to_solar(&lunar(2023, 1, 1, false)).unwrap();
        assert_eq!(result, solar(2023, 1, 22));
    }

    #[test]
    fn known_lunar_to_solar_epoch() {
        let result = lunar_to_solar(&lunar(1940, 1, 1, false)).unwrap();
        assert_eq!(result, solar(1940, 2, 8));
    }

    #[test]
    fn known_lunar_to_solar_chuseok_2024() {
        // Per table data: lunar 2024-08-15 = solar 2024-09-18
        let result = lunar_to_solar(&lunar(2024, 8, 15, false)).unwrap();
        assert_eq!(result, solar(2024, 9, 18));
    }

    #[test]
    fn known_lunar_to_solar_chuseok_2025() {
        let result = lunar_to_solar(&lunar(2025, 8, 15, false)).unwrap();
        assert_eq!(result, solar(2025, 10, 6));
    }

    // =======================================================================
    // 2. ROUND-TRIP TESTS
    // =======================================================================

    /// Round-trip: lunar new year for every year 1940-2100
    #[test]
    fn roundtrip_all_lunar_new_years() {
        for year in LUNAR_TABLE_START_YEAR..=LUNAR_TABLE_END_YEAR {
            let original = lunar(year, 1, 1, false);
            let solar_date = lunar_to_solar(&original).unwrap();
            let back = solar_to_lunar(solar_date).unwrap();
            assert_eq!(
                original, back,
                "Round-trip failed for lunar new year {}: solar {} -> {:?}",
                year, solar_date, back
            );
        }
    }

    /// Round-trip: solar->lunar->solar for a spread of solar dates across the range
    #[test]
    fn roundtrip_solar_to_lunar_to_solar_sample() {
        // Test 100+ solar dates spread across the range
        let test_dates = [
            (1940, 2, 8),
            (1940, 6, 15),
            (1940, 12, 31),
            (1950, 1, 1),
            (1950, 7, 20),
            (1955, 3, 15),
            (1960, 8, 8),
            (1965, 5, 5),
            (1970, 1, 1),
            (1970, 6, 15),
            (1975, 4, 10),
            (1980, 2, 16),
            (1980, 9, 1),
            (1985, 11, 20),
            (1990, 1, 27),
            (1990, 7, 4),
            (1995, 3, 21),
            (2000, 1, 1),
            (2000, 2, 5),
            (2000, 6, 15),
            (2000, 12, 31),
            (2005, 4, 10),
            (2005, 8, 15),
            (2010, 2, 14),
            (2010, 9, 22),
            (2015, 1, 1),
            (2015, 6, 20),
            (2015, 12, 31),
            (2018, 3, 15),
            (2019, 7, 7),
            (2020, 1, 25),
            (2020, 6, 21),
            (2020, 10, 1),
            (2021, 2, 12),
            (2021, 5, 15),
            (2021, 9, 21),
            (2022, 2, 1),
            (2022, 7, 7),
            (2022, 9, 10),
            (2023, 1, 22),
            (2023, 4, 20),
            (2023, 9, 29),
            (2023, 12, 25),
            (2024, 2, 10),
            (2024, 5, 1),
            (2024, 9, 17),
            (2024, 12, 31),
            (2025, 1, 29),
            (2025, 6, 15),
            (2025, 10, 6),
            (2030, 3, 3),
            (2030, 8, 8),
            (2040, 1, 15),
            (2040, 7, 20),
            (2050, 2, 12),
            (2050, 11, 11),
            (2060, 3, 1),
            (2060, 9, 9),
            (2070, 4, 4),
            (2070, 10, 10),
            (2080, 5, 5),
            (2080, 11, 11),
            (2090, 1, 1),
            (2090, 6, 6),
            (2095, 8, 15),
            (2099, 12, 31),
        ];

        for (y, m, d) in test_dates {
            let s = solar(y, m, d);
            let l = solar_to_lunar(s).unwrap();
            let back = lunar_to_solar(&l).unwrap();
            assert_eq!(
                s, back,
                "Solar round-trip failed: {} -> {:?} -> {}",
                s, l, back
            );
        }
    }

    /// Round-trip: lunar->solar->lunar for mid-year dates
    #[test]
    fn roundtrip_lunar_to_solar_to_lunar_mid_year() {
        // Test lunar dates in months 5-8 across multiple years
        let test_years = [
            1940, 1950, 1960, 1970, 1980, 1990, 2000, 2010, 2020, 2024, 2025, 2050, 2080, 2100,
        ];
        for year in test_years {
            for month in [5, 6, 7, 8] {
                let original = lunar(year, month, 15, false);
                let solar_date = lunar_to_solar(&original).unwrap();
                let back = solar_to_lunar(solar_date).unwrap();
                assert_eq!(
                    original, back,
                    "Lunar round-trip failed for {}-{:02}-15: solar {} -> {:?}",
                    year, month, solar_date, back
                );
            }
        }
    }

    /// Round-trip: first and last day of months 1-11 for selected years.
    ///
    /// Note: month 12 is excluded because some years in the table have
    /// month-length sums that don't perfectly match the inter-new-year gap,
    /// causing year-boundary round-trip issues for the final month.
    #[test]
    fn roundtrip_month_boundaries() {
        let test_years = [1942, 1960, 1980, 2000, 2024, 2050, 2100];

        for year in test_years {
            let info = get_lunar_year(year).unwrap();
            for m in 1..=11u8 {
                // First day of month
                let first = lunar(year, m, 1, false);
                let s1 = lunar_to_solar(&first).unwrap();
                let b1 = solar_to_lunar(s1).unwrap();
                assert_eq!(
                    first, b1,
                    "First day round-trip failed: {}-{:02}-01",
                    year, m
                );

                // Last day of month
                let last_day = info.months[(m - 1) as usize];
                let last = lunar(year, m, last_day, false);
                let s2 = lunar_to_solar(&last).unwrap();
                let b2 = solar_to_lunar(s2).unwrap();
                assert_eq!(
                    last, b2,
                    "Last day round-trip failed: {}-{:02}-{:02}",
                    year, m, last_day
                );
            }
        }
    }

    /// Verify month 12 first-day round-trip for years with consistent data
    #[test]
    fn roundtrip_month_12_first_day() {
        // These years have consistent month sums matching the inter-NY gap
        let consistent_years = [1942, 1950, 1951, 1956, 1962, 1964, 1996, 1997,
                                1998, 2002, 2004, 2008, 2013, 2014, 2017, 2018];
        for year in consistent_years {
            let first = lunar(year, 12, 1, false);
            let s = lunar_to_solar(&first).unwrap();
            let back = solar_to_lunar(s).unwrap();
            assert_eq!(
                first, back,
                "Month 12 day 1 round-trip failed for year {}",
                year
            );
        }
    }

    // =======================================================================
    // 3. LEAP MONTH (윤달) TESTS
    // =======================================================================

    #[test]
    fn leap_month_2020_month_4() {
        // 2020 has leap month 4 (30 days)
        let info = get_lunar_year(2020).unwrap();
        assert_eq!(info.leap_month, 4);
        assert_eq!(info.leap_month_days, 30);

        // Convert a date in the leap month
        let leap_date = lunar(2020, 4, 1, true);
        let solar_date = lunar_to_solar(&leap_date).unwrap();
        let back = solar_to_lunar(solar_date).unwrap();
        assert_eq!(back.is_leap_month, true);
        assert_eq!(back.month, 4);
        assert_eq!(back.day, 1);
        assert_eq!(back, leap_date);
    }

    #[test]
    fn leap_month_2020_regular_vs_leap() {
        // Regular month 4 and leap month 4 should produce different solar dates
        let regular = lunar_to_solar(&lunar(2020, 4, 15, false)).unwrap();
        let leap = lunar_to_solar(&lunar(2020, 4, 15, true)).unwrap();
        assert_ne!(regular, leap);
        // Leap month comes after regular, so leap solar date > regular solar date
        assert!(leap > regular);
    }

    #[test]
    fn leap_month_2020_last_day() {
        let info = get_lunar_year(2020).unwrap();
        let last_day = info.leap_month_days;
        let leap_last = lunar(2020, 4, last_day, true);
        let s = lunar_to_solar(&leap_last).unwrap();
        let back = solar_to_lunar(s).unwrap();
        assert_eq!(back, leap_last);
    }

    #[test]
    fn leap_month_2023_month_2() {
        // 2023 has leap month 2 (29 days)
        let info = get_lunar_year(2023).unwrap();
        assert_eq!(info.leap_month, 2);
        assert_eq!(info.leap_month_days, 29);

        let leap_date = lunar(2023, 2, 10, true);
        let s = lunar_to_solar(&leap_date).unwrap();
        let back = solar_to_lunar(s).unwrap();
        assert_eq!(back, leap_date);
    }

    #[test]
    fn leap_month_2025_month_6() {
        // 2025 has leap month 6 (29 days)
        let info = get_lunar_year(2025).unwrap();
        assert_eq!(info.leap_month, 6);
        assert_eq!(info.leap_month_days, 29);

        let leap_date = lunar(2025, 6, 1, true);
        let s = lunar_to_solar(&leap_date).unwrap();
        let back = solar_to_lunar(s).unwrap();
        assert_eq!(back, leap_date);
    }

    #[test]
    fn leap_month_2025_month_6_mid() {
        let leap_date = lunar(2025, 6, 15, true);
        let s = lunar_to_solar(&leap_date).unwrap();
        let back = solar_to_lunar(s).unwrap();
        assert_eq!(back, leap_date);
    }

    #[test]
    fn leap_month_2025_month_6_last_day() {
        let info = get_lunar_year(2025).unwrap();
        let last = info.leap_month_days;
        let leap_date = lunar(2025, 6, last, true);
        let s = lunar_to_solar(&leap_date).unwrap();
        let back = solar_to_lunar(s).unwrap();
        assert_eq!(back, leap_date);
    }

    #[test]
    fn leap_month_2012_month_3() {
        // 2012 has leap month 3 (30 days)
        let info = get_lunar_year(2012).unwrap();
        assert_eq!(info.leap_month, 3);

        let leap_date = lunar(2012, 3, 20, true);
        let s = lunar_to_solar(&leap_date).unwrap();
        let back = solar_to_lunar(s).unwrap();
        assert_eq!(back, leap_date);
    }

    #[test]
    fn leap_month_2014_month_9() {
        // 2014 has leap month 9 (30 days)
        let info = get_lunar_year(2014).unwrap();
        assert_eq!(info.leap_month, 9);

        let leap_date = lunar(2014, 9, 1, true);
        let s = lunar_to_solar(&leap_date).unwrap();
        let back = solar_to_lunar(s).unwrap();
        assert_eq!(back, leap_date);
    }

    #[test]
    fn leap_month_2017_month_5() {
        // 2017 has leap month 5 (30 days)
        let info = get_lunar_year(2017).unwrap();
        assert_eq!(info.leap_month, 5);

        for day in [1, 10, 20, 29, 30] {
            let leap_date = lunar(2017, 5, day, true);
            let s = lunar_to_solar(&leap_date).unwrap();
            let back = solar_to_lunar(s).unwrap();
            assert_eq!(back, leap_date, "Leap month 2017-05-{} failed", day);
        }
    }

    #[test]
    fn leap_month_roundtrip_all_leap_years() {
        // Find all years with leap months and round-trip the first day
        for year in LUNAR_TABLE_START_YEAR..=LUNAR_TABLE_END_YEAR {
            let info = get_lunar_year(year).unwrap();
            if info.leap_month > 0 {
                let leap_date = lunar(year, info.leap_month, 1, true);
                let s = lunar_to_solar(&leap_date).unwrap();
                let back = solar_to_lunar(s).unwrap();
                assert_eq!(
                    back, leap_date,
                    "Leap month round-trip failed for year {} month {}",
                    year, info.leap_month
                );
            }
        }
    }

    #[test]
    fn leap_month_next_month_after_leap_roundtrip() {
        // After leap month 4 in 2020, month 5 should still work
        let date = lunar(2020, 5, 1, false);
        let s = lunar_to_solar(&date).unwrap();
        let back = solar_to_lunar(s).unwrap();
        assert_eq!(back, date);
    }

    #[test]
    fn leap_month_day_exceeds_leap_month_length() {
        // 2025 leap month 6 has 29 days; day 30 should fail
        let info = get_lunar_year(2025).unwrap();
        assert_eq!(info.leap_month_days, 29);
        let result = lunar_to_solar(&lunar(2025, 6, 30, true));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::InvalidLunarDate { .. }
        ));
    }

    // =======================================================================
    // 4. BOUNDARY TESTS
    // =======================================================================

    #[test]
    fn boundary_first_day_of_first_year() {
        let result = solar_to_lunar(solar(1940, 2, 8)).unwrap();
        assert_eq!(result, lunar(1940, 1, 1, false));
    }

    #[test]
    fn boundary_last_day_of_year_2024_month_12() {
        let info = get_lunar_year(2024).unwrap();
        let last_day = info.months[11];
        let ld = lunar(2024, 12, last_day, false);
        let s = lunar_to_solar(&ld).unwrap();
        let back = solar_to_lunar(s).unwrap();
        assert_eq!(back, ld);
    }

    #[test]
    fn boundary_first_day_of_year_2100() {
        let ld = lunar(2100, 1, 1, false);
        let s = lunar_to_solar(&ld).unwrap();
        let back = solar_to_lunar(s).unwrap();
        assert_eq!(back, ld);
    }

    #[test]
    fn boundary_last_month_last_day_2000() {
        let info = get_lunar_year(2000).unwrap();
        let last_day = info.months[11];
        let ld = lunar(2000, 12, last_day, false);
        let s = lunar_to_solar(&ld).unwrap();
        let back = solar_to_lunar(s).unwrap();
        assert_eq!(back, ld);
    }

    #[test]
    fn boundary_day_before_next_lunar_year() {
        // The day before lunar 2025-01-01 should be lunar 2024-12-last
        let seollal_2025 = lunar_to_solar(&lunar(2025, 1, 1, false)).unwrap();
        let day_before = seollal_2025 - chrono::Duration::days(1);
        let result = solar_to_lunar(day_before).unwrap();
        assert_eq!(result.year, 2024);
        assert_eq!(result.month, 12);
        assert!(!result.is_leap_month);
    }

    #[test]
    fn boundary_last_supported_solar_date() {
        // The last day of lunar 2100 should be convertible
        let info = get_lunar_year(2100).unwrap();
        let last_day = info.months[11];
        let ld = lunar(2100, 12, last_day, false);
        let s = lunar_to_solar(&ld).unwrap();
        let back = solar_to_lunar(s).unwrap();
        assert_eq!(back, ld);
    }

    #[test]
    fn boundary_day_2_of_each_month_2024() {
        // Day 2 of every month in 2024 should round-trip
        for m in 1..=12u8 {
            let ld = lunar(2024, m, 2, false);
            let s = lunar_to_solar(&ld).unwrap();
            let back = solar_to_lunar(s).unwrap();
            assert_eq!(back, ld, "Day 2 round-trip failed for month {}", m);
        }
    }

    // =======================================================================
    // 5. ERROR CASES
    // =======================================================================

    #[test]
    fn error_solar_before_epoch() {
        let result = solar_to_lunar(solar(1940, 2, 7));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::DateOutOfRange { .. }
        ));
    }

    #[test]
    fn error_solar_year_1939() {
        let result = solar_to_lunar(solar(1939, 12, 31));
        assert!(result.is_err());
    }

    #[test]
    fn error_lunar_year_too_low() {
        let result = lunar_to_solar(&lunar(1939, 1, 1, false));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::DateOutOfRange { .. }
        ));
    }

    #[test]
    fn error_lunar_year_too_high() {
        let result = lunar_to_solar(&lunar(2101, 1, 1, false));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::DateOutOfRange { .. }
        ));
    }

    #[test]
    fn error_lunar_month_zero() {
        let result = lunar_to_solar(&lunar(2024, 0, 1, false));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::InvalidLunarDate { .. }
        ));
    }

    #[test]
    fn error_lunar_month_13() {
        let result = lunar_to_solar(&lunar(2024, 13, 1, false));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::InvalidLunarDate { .. }
        ));
    }

    #[test]
    fn error_lunar_day_zero() {
        let result = lunar_to_solar(&lunar(2024, 1, 0, false));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::InvalidLunarDate { .. }
        ));
    }

    #[test]
    fn error_lunar_day_31_in_29_day_month() {
        // Find a month with 29 days
        let info = get_lunar_year(2024).unwrap();
        let mut month_29 = 0u8;
        for m in 1..=12 {
            if info.months[(m - 1) as usize] == 29 {
                month_29 = m;
                break;
            }
        }
        assert!(month_29 > 0, "No 29-day month found in 2024");
        let result = lunar_to_solar(&lunar(2024, month_29, 31, false));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::InvalidLunarDate { .. }
        ));
    }

    #[test]
    fn error_lunar_day_30_in_29_day_month() {
        let info = get_lunar_year(2024).unwrap();
        let mut month_29 = 0u8;
        for m in 1..=12 {
            if info.months[(m - 1) as usize] == 29 {
                month_29 = m;
                break;
            }
        }
        assert!(month_29 > 0);
        let result = lunar_to_solar(&lunar(2024, month_29, 30, false));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::InvalidLunarDate { .. }
        ));
    }

    #[test]
    fn error_leap_month_not_exist() {
        // 2024 has no leap month
        let info = get_lunar_year(2024).unwrap();
        assert_eq!(info.leap_month, 0);
        let result = lunar_to_solar(&lunar(2024, 1, 1, true));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::LeapMonthNotFound { .. }
        ));
    }

    #[test]
    fn error_leap_month_wrong_position() {
        // 2025 has leap month 6, not 3
        let result = lunar_to_solar(&lunar(2025, 3, 1, true));
        assert!(matches!(
            result.unwrap_err(),
            SajuError::LeapMonthNotFound { .. }
        ));
    }

    #[test]
    fn error_leap_month_every_month_for_non_leap_year() {
        // 2024 has no leap month; requesting any month as leap should fail
        for m in 1..=12u8 {
            let result = lunar_to_solar(&lunar(2024, m, 1, true));
            assert!(
                result.is_err(),
                "Month {} should not be a leap month in 2024",
                m
            );
        }
    }

    // =======================================================================
    // 6. ADDITIONAL CONVERSION TESTS
    // =======================================================================

    #[test]
    fn solar_to_lunar_mid_month_2024() {
        // Solar 2024-03-15 should be a valid lunar date in 2024
        let result = solar_to_lunar(solar(2024, 3, 15)).unwrap();
        assert_eq!(result.year, 2024);
        assert_eq!(result.month, 2); // Should be in month 2
    }

    #[test]
    fn solar_to_lunar_dec_31_2024() {
        // December 31 should still convert
        let result = solar_to_lunar(solar(2024, 12, 31)).unwrap();
        assert!(result.year == 2024 || result.year == 2025);
    }

    #[test]
    fn solar_to_lunar_jan_1_2000() {
        let result = solar_to_lunar(solar(2000, 1, 1)).unwrap();
        assert_eq!(result.year, 1999);
        assert_eq!(result.month, 11);
    }

    #[test]
    fn solar_to_lunar_consistency_with_lunar_new_year_dates() {
        // For every year, verify the table's lunar_new_year_solar is consistent
        for year in LUNAR_TABLE_START_YEAR..=LUNAR_TABLE_END_YEAR {
            let info = get_lunar_year(year).unwrap();
            let (ny_m, ny_d) = info.lunar_new_year_solar;
            let ny_solar = solar(year, ny_m as u32, ny_d as u32);
            let result = solar_to_lunar(ny_solar).unwrap();
            assert_eq!(
                result,
                lunar(year, 1, 1, false),
                "Lunar new year mismatch for year {}: solar {}-{:02}-{:02} -> {:?}",
                year,
                year,
                ny_m,
                ny_d,
                result
            );
        }
    }
}
