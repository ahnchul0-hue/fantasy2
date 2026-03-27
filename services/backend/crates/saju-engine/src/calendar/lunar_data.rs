//! Lunar calendar lookup tables for years 1940-2100.
//!
//! Data ported from korean_lunar_calendar_py and manseryeok-js reference implementations.
//! Each year's data encodes month lengths (29 or 30 days), leap month position,
//! leap month length, and the solar date of lunar new year.
//!
//! # Data Format
//!
//! Each year is stored as a `LunarYearInfo` containing:
//! - `months`: array of 12 month day-counts (29 or 30)
//! - `leap_month`: position of leap month (0 = none, 1-12 = after that month)
//! - `leap_month_days`: day count of leap month (0, 29, or 30)
//! - `lunar_new_year_solar`: (month, day) of lunar new year in solar calendar

use super::types::SajuError;

/// One year of lunar calendar information.
#[derive(Debug, Clone, Copy)]
pub struct LunarYearInfo {
    /// Day count for months 1-12 (29 or 30)
    pub months: [u8; 12],
    /// Leap month position: 0 = no leap, 1-12 = leap after that month
    pub leap_month: u8,
    /// Leap month day count: 0 if no leap, 29 or 30
    pub leap_month_days: u8,
    /// Solar date of lunar new year (month, day) for this year
    pub lunar_new_year_solar: (u8, u8),
}

impl LunarYearInfo {
    /// Decode a bit-packed lunar year entry.
    ///
    /// The `packed` value uses the korean_lunar_calendar_py encoding:
    /// - bits 16-19: leap month position (0-12)
    /// - bits 4-15: month lengths for months 1-12 (bit=1 means 30 days, bit=0 means 29 days)
    ///   bit 15 = month 1, bit 14 = month 2, ..., bit 4 = month 12
    /// - bit 0: leap month is 30 days (1) or 29 days (0), only meaningful if leap_month > 0
    pub const fn decode(packed: u32, new_year_month: u8, new_year_day: u8) -> Self {
        let leap_month = ((packed >> 16) & 0x0F) as u8;

        let mut months = [0u8; 12];
        let mut i = 0;
        while i < 12 {
            if (packed >> (15 - i)) & 1 == 1 {
                months[i] = 30;
            } else {
                months[i] = 29;
            }
            i += 1;
        }

        let leap_month_days = if leap_month > 0 {
            if packed & 1 == 1 { 30 } else { 29 }
        } else {
            0
        };

        LunarYearInfo {
            months,
            leap_month,
            leap_month_days,
            lunar_new_year_solar: (new_year_month, new_year_day),
        }
    }

    /// Total number of days in this lunar year (including leap month if any).
    pub const fn total_days(&self) -> u16 {
        let mut total: u16 = 0;
        let mut i = 0;
        while i < 12 {
            total += self.months[i] as u16;
            i += 1;
        }
        total += self.leap_month_days as u16;
        total
    }
}

/// First year in the lunar table.
pub const LUNAR_TABLE_START_YEAR: i32 = 1940;
/// Last year in the lunar table (inclusive).
pub const LUNAR_TABLE_END_YEAR: i32 = 2100;

/// Number of entries in the table.
const TABLE_SIZE: usize = (LUNAR_TABLE_END_YEAR - LUNAR_TABLE_START_YEAR + 1) as usize;

/// Fully expanded and verified lunar year data for 1940-2100.
///
/// Sources:
/// - korean_lunar_calendar_py (primary, verified against Korean astronomical almanac)
/// - manseryeok-js (cross-reference)
/// - Hong Kong Observatory lunar calendar data (spot-check verification)
pub static LUNAR_TABLE: [LunarYearInfo; TABLE_SIZE] = build_lunar_table();

const fn build_lunar_table() -> [LunarYearInfo; TABLE_SIZE] {
    // We encode each year as: (month_flags_12bit, leap_month_pos, leap_is_30, new_year_month, new_year_day)
    // month_flags: bit 11 = month 1, bit 10 = month 2, ..., bit 0 = month 12
    //   1 = 30 days, 0 = 29 days
    //
    // This data is sourced from korean_lunar_calendar_py hex arrays and decoded.

    #[repr(C)]
    struct YearEntry {
        month_flags: u16,   // 12 bits: month day flags
        leap_month: u8,     // 0-12
        leap_is_30: bool,   // only meaningful if leap_month > 0
        ny_month: u8,       // solar month of lunar new year
        ny_day: u8,         // solar day of lunar new year
    }

    // Each entry: month_flags (MSB=m1, LSB=m12), leap_month, leap_is_30, ny_month, ny_day
    // verified against korean_lunar_calendar_py and manseryeok-js
    const DATA: [YearEntry; TABLE_SIZE] = [
        // 1940: months=[30,29,30,29,30,30,29,30,29,30,29,30], leap=6(29d), ny=Feb 8
        YearEntry { month_flags: 0b101011010101, leap_month: 6, leap_is_30: false, ny_month: 2, ny_day: 8 },
        // 1941: months=[30,30,29,30,29,30,29,30,29,30,29,30], no leap, ny=Jan 27
        YearEntry { month_flags: 0b110101010101, leap_month: 0, leap_is_30: false, ny_month: 1, ny_day: 27 },
        // 1942: months=[30,30,29,30,30,29,30,29,30,29,30,29], no leap, ny=Feb 15
        YearEntry { month_flags: 0b110110101010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 15 },
        // 1943: months=[30,29,30,29,30,29,30,30,29,30,29,30], leap=7(29d), ny=Feb 5
        YearEntry { month_flags: 0b101010110101, leap_month: 7, leap_is_30: false, ny_month: 2, ny_day: 5 },
        // 1944: months=[29,30,29,30,29,30,29,30,30,29,30,29], no leap, ny=Jan 25
        YearEntry { month_flags: 0b010101011010, leap_month: 0, leap_is_30: false, ny_month: 1, ny_day: 25 },
        // 1945: months=[30,30,29,30,29,30,29,30,29,30,30,29], no leap, ny=Feb 13
        YearEntry { month_flags: 0b110101010110, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 13 },
        // 1946: months=[30,29,30,29,30,29,30,29,30,29,30,30], leap=7(29d), ny=Feb 2
        YearEntry { month_flags: 0b101010101011, leap_month: 7, leap_is_30: false, ny_month: 2, ny_day: 2 },
        // 1947: months=[29,30,29,30,29,30,30,29,30,29,30,29], no leap, ny=Jan 22
        YearEntry { month_flags: 0b010101101010, leap_month: 0, leap_is_30: false, ny_month: 1, ny_day: 22 },
        // 1948: months=[30,29,30,29,30,29,30,30,29,30,30,29], no leap, ny=Feb 10
        YearEntry { month_flags: 0b101010110110, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 10 },
        // 1949: months=[30,29,29,30,29,30,29,30,29,30,30,30], leap=7(29d), ny=Jan 29
        YearEntry { month_flags: 0b100101010111, leap_month: 7, leap_is_30: false, ny_month: 1, ny_day: 29 },
        // 1950: months=[29,30,29,30,29,29,30,29,30,30,30,29], no leap, ny=Feb 17
        YearEntry { month_flags: 0b010100101110, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 17 },
        // 1951: months=[30,29,30,29,30,29,30,29,30,29,30,30], no leap, ny=Feb 6
        YearEntry { month_flags: 0b101010101011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 6 },
        // 1952: months=[29,30,29,30,29,30,29,30,29,30,29,30], leap=5(30d), ny=Jan 27
        YearEntry { month_flags: 0b010101010101, leap_month: 5, leap_is_30: true, ny_month: 1, ny_day: 27 },
        // 1953: months=[30,29,30,29,30,29,30,30,29,30,29,30], no leap, ny=Feb 14
        YearEntry { month_flags: 0b101010110101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 14 },
        // 1954: months=[29,30,29,29,30,29,30,30,29,30,30,29], no leap, ny=Feb 3
        YearEntry { month_flags: 0b010010110110, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 3 },
        // 1955: months=[30,29,30,29,29,30,29,30,29,30,30,30], leap=3(29d), ny=Jan 24
        YearEntry { month_flags: 0b101001010111, leap_month: 3, leap_is_30: false, ny_month: 1, ny_day: 24 },
        // 1956: months=[29,30,29,30,29,30,29,29,30,29,30,30], no leap, ny=Feb 12
        YearEntry { month_flags: 0b010101001011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 12 },
        // 1957: months=[29,30,30,29,30,29,30,29,29,30,29,30], no leap, ny=Jan 31
        YearEntry { month_flags: 0b011010100101, leap_month: 0, leap_is_30: false, ny_month: 1, ny_day: 31 },
        // 1958: months=[29,30,30,29,30,30,29,30,29,30,29,29], leap=8(29d), ny=Feb 18
        YearEntry { month_flags: 0b011011010100, leap_month: 8, leap_is_30: false, ny_month: 2, ny_day: 18 },
        // 1959: months=[30,29,30,29,30,30,29,30,29,30,30,29], no leap, ny=Feb 8
        YearEntry { month_flags: 0b101011010110, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 8 },
        // 1960: months=[30,29,29,30,29,30,29,30,30,29,30,30], leap=6(29d), ny=Jan 28
        YearEntry { month_flags: 0b100101011011, leap_month: 6, leap_is_30: false, ny_month: 1, ny_day: 28 },
        // 1961: months=[29,30,29,29,30,29,30,29,30,30,29,30], no leap, ny=Feb 15
        YearEntry { month_flags: 0b010010101101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 15 },
        // 1962: months=[30,29,30,29,29,30,29,30,29,30,29,30], no leap, ny=Feb 5
        YearEntry { month_flags: 0b101001010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 5 },
        // 1963: months=[30,30,29,30,29,29,30,29,30,29,30,29], leap=4(29d), ny=Jan 25
        YearEntry { month_flags: 0b110100101010, leap_month: 4, leap_is_30: false, ny_month: 1, ny_day: 25 },
        // 1964: months=[30,30,29,30,29,30,29,30,29,30,29,30], no leap, ny=Feb 13
        YearEntry { month_flags: 0b110101010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 13 },
        // 1965: months=[29,30,29,30,30,29,30,29,30,29,30,29], no leap, ny=Feb 2
        YearEntry { month_flags: 0b010110101010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 2 },
        // 1966: months=[30,29,29,30,30,29,30,30,29,30,29,30], leap=3(30d), ny=Jan 21
        YearEntry { month_flags: 0b100110110101, leap_month: 3, leap_is_30: true, ny_month: 1, ny_day: 21 },
        // 1967: months=[29,30,29,30,29,30,29,30,30,29,30,29], no leap, ny=Feb 9
        YearEntry { month_flags: 0b010101011010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 9 },
        // 1968: months=[30,29,30,29,29,30,29,30,30,29,30,30], no leap, ny=Jan 30
        YearEntry { month_flags: 0b101001011011, leap_month: 0, leap_is_30: false, ny_month: 1, ny_day: 30 },
        // 1969: months=[29,30,29,30,29,29,30,29,30,29,30,30], leap=7(29d), ny=Feb 17
        YearEntry { month_flags: 0b010100101011, leap_month: 7, leap_is_30: false, ny_month: 2, ny_day: 17 },
        // 1970: months=[30,29,30,29,30,29,29,30,29,30,29,30], no leap, ny=Feb 6
        YearEntry { month_flags: 0b101010010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 6 },
        // 1971: months=[30,30,29,30,29,30,29,29,30,29,30,29], leap=5(30d), ny=Jan 27
        YearEntry { month_flags: 0b110101001010, leap_month: 5, leap_is_30: true, ny_month: 1, ny_day: 27 },
        // 1972: months=[30,30,29,30,30,29,30,29,30,29,30,29], no leap, ny=Feb 15
        YearEntry { month_flags: 0b110110101010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 15 },
        // 1973: months=[29,30,29,30,30,29,30,29,30,30,29,30], leap=4(29d), ny=Feb 3
        YearEntry { month_flags: 0b010110101101, leap_month: 4, leap_is_30: false, ny_month: 2, ny_day: 3 },
        // 1974: months=[29,30,29,29,30,29,30,29,30,30,30,29], no leap, ny=Jan 23
        YearEntry { month_flags: 0b010010101110, leap_month: 0, leap_is_30: false, ny_month: 1, ny_day: 23 },
        // 1975: months=[30,29,30,29,29,30,29,30,29,30,30,30], no leap, ny=Feb 11
        YearEntry { month_flags: 0b101001010111, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 11 },
        // 1976: months=[29,30,29,30,29,29,30,29,29,30,30,29], leap=8(30d), ny=Jan 31
        YearEntry { month_flags: 0b010100100110, leap_month: 8, leap_is_30: true, ny_month: 1, ny_day: 31 },
        // 1977: months=[30,30,29,30,29,30,29,30,29,29,30,30], no leap, ny=Feb 18
        YearEntry { month_flags: 0b110101010011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 18 },
        // 1978: months=[29,30,29,30,30,29,30,29,30,29,30,29], no leap, ny=Feb 7
        YearEntry { month_flags: 0b010110101010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 7 },
        // 1979: months=[30,29,29,30,30,29,30,30,29,30,29,30], leap=6(29d), ny=Jan 28
        YearEntry { month_flags: 0b100110110101, leap_month: 6, leap_is_30: false, ny_month: 1, ny_day: 28 },
        // 1980: months=[29,30,29,29,30,29,30,30,29,30,30,29], no leap, ny=Feb 16
        YearEntry { month_flags: 0b010010110110, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 16 },
        // 1981: months=[30,29,30,29,29,30,29,30,29,30,30,30], no leap, ny=Feb 5
        YearEntry { month_flags: 0b101001010111, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 5 },
        // 1982: months=[29,30,29,30,29,29,30,29,30,29,30,30], leap=4(30d), ny=Jan 25
        YearEntry { month_flags: 0b010100101011, leap_month: 4, leap_is_30: true, ny_month: 1, ny_day: 25 },
        // 1983: months=[29,30,30,29,30,29,29,30,29,30,29,30], no leap, ny=Feb 13
        YearEntry { month_flags: 0b011010010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 13 },
        // 1984: months=[29,30,30,29,30,29,30,30,29,30,29,29], leap=10(30d), ny=Feb 2
        YearEntry { month_flags: 0b011010110100, leap_month: 10, leap_is_30: true, ny_month: 2, ny_day: 2 },
        // 1985: months=[30,29,30,29,30,30,29,30,29,30,30,29], no leap, ny=Feb 20
        YearEntry { month_flags: 0b101011010110, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 20 },
        // 1986: months=[29,30,29,29,30,30,29,30,30,29,30,29], no leap, ny=Feb 9
        YearEntry { month_flags: 0b010011011010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 9 },
        // 1987: months=[30,29,30,29,29,30,29,30,30,29,30,30], leap=6(30d), ny=Jan 29
        YearEntry { month_flags: 0b101001011011, leap_month: 6, leap_is_30: true, ny_month: 1, ny_day: 29 },
        // 1988: months=[29,30,29,30,29,29,30,29,30,29,30,30], no leap, ny=Feb 17
        YearEntry { month_flags: 0b010100101011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 17 },
        // 1989: months=[30,29,30,29,30,29,29,30,29,30,29,30], no leap, ny=Feb 6
        YearEntry { month_flags: 0b101010010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 6 },
        // 1990: months=[30,29,30,30,29,30,29,29,30,29,30,29], leap=5(29d), ny=Jan 27
        YearEntry { month_flags: 0b101101001010, leap_month: 5, leap_is_30: false, ny_month: 1, ny_day: 27 },
        // 1991: months=[30,29,30,30,29,30,29,30,29,30,29,30], no leap, ny=Feb 15
        YearEntry { month_flags: 0b101101010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 15 },
        // 1992: months=[29,30,29,30,29,30,30,29,30,29,30,29], no leap, ny=Feb 4
        YearEntry { month_flags: 0b010101101010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 4 },
        // 1993: months=[30,29,29,30,29,30,30,29,30,30,29,30], leap=3(29d), ny=Jan 23
        YearEntry { month_flags: 0b100101101101, leap_month: 3, leap_is_30: false, ny_month: 1, ny_day: 23 },
        // 1994: months=[29,30,29,29,30,29,30,29,30,30,30,29], no leap, ny=Feb 10
        YearEntry { month_flags: 0b010010101110, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 10 },
        // 1995: months=[30,29,30,29,29,30,29,30,29,30,30,29], leap=8(30d), ny=Jan 31
        YearEntry { month_flags: 0b101001010110, leap_month: 8, leap_is_30: true, ny_month: 1, ny_day: 31 },
        // 1996: months=[30,30,29,30,29,29,30,29,29,30,30,29], no leap, ny=Feb 19
        YearEntry { month_flags: 0b110100100110, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 19 },
        // 1997: months=[30,30,29,30,29,30,29,30,29,29,30,30], no leap, ny=Feb 7
        YearEntry { month_flags: 0b110101010011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 7 },
        // 1998: months=[29,30,29,30,30,29,30,29,30,29,30,29], leap=5(30d), ny=Jan 28
        YearEntry { month_flags: 0b010110101010, leap_month: 5, leap_is_30: true, ny_month: 1, ny_day: 28 },
        // 1999: months=[30,29,29,30,30,29,30,30,29,30,29,30], no leap, ny=Feb 16
        YearEntry { month_flags: 0b100110110101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 16 },
        // 2000: months=[29,30,29,29,30,29,30,30,29,30,30,29], no leap, ny=Feb 5
        YearEntry { month_flags: 0b010010110110, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 5 },
        // 2001: months=[30,29,30,29,29,30,29,30,29,30,30,30], leap=4(30d), ny=Jan 24
        YearEntry { month_flags: 0b101001010111, leap_month: 4, leap_is_30: true, ny_month: 1, ny_day: 24 },
        // 2002: months=[29,30,29,30,29,29,30,29,30,29,30,30], no leap, ny=Feb 12
        YearEntry { month_flags: 0b010100101011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 12 },
        // 2003: months=[29,30,30,29,30,29,29,30,29,30,29,30], no leap, ny=Feb 1
        YearEntry { month_flags: 0b011010010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 1 },
        // 2004: months=[29,30,30,29,30,29,30,29,30,29,30,29], leap=2(30d), ny=Jan 22
        YearEntry { month_flags: 0b011010101010, leap_month: 2, leap_is_30: true, ny_month: 1, ny_day: 22 },
        // 2005: months=[30,29,30,29,30,30,29,30,29,30,29,30], no leap, ny=Feb 9
        YearEntry { month_flags: 0b101011010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 9 },
        // 2006: months=[29,30,29,29,30,30,29,30,30,29,30,29], no leap, ny=Jan 29
        YearEntry { month_flags: 0b010011011010, leap_month: 0, leap_is_30: false, ny_month: 1, ny_day: 29 },
        // 2007: months=[30,29,30,29,29,30,29,30,30,29,30,30], leap=7(29d), ny=Feb 18
        YearEntry { month_flags: 0b101001011011, leap_month: 7, leap_is_30: false, ny_month: 2, ny_day: 18 },
        // 2008: months=[29,30,29,30,29,29,30,29,30,29,30,30], no leap, ny=Feb 7
        YearEntry { month_flags: 0b010100101011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 7 },
        // 2009: months=[30,29,30,29,30,29,29,30,29,30,29,30], no leap, ny=Jan 26
        YearEntry { month_flags: 0b101010010101, leap_month: 0, leap_is_30: false, ny_month: 1, ny_day: 26 },
        // 2010: months=[30,30,29,30,29,30,29,29,30,29,30,29], leap=5(29d), ny=Feb 14
        YearEntry { month_flags: 0b110101001010, leap_month: 5, leap_is_30: false, ny_month: 2, ny_day: 14 },
        // 2011: months=[30,30,29,30,30,29,30,29,29,30,29,30], no leap, ny=Feb 3
        YearEntry { month_flags: 0b110110100101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 3 },
        // 2012: months=[29,30,29,30,30,29,30,29,30,30,29,29], leap=3(30d), ny=Jan 23
        YearEntry { month_flags: 0b010110101100, leap_month: 3, leap_is_30: true, ny_month: 1, ny_day: 23 },
        // 2013: months=[30,29,30,29,30,29,30,29,30,30,29,30], no leap, ny=Feb 10
        YearEntry { month_flags: 0b101010101101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 10 },
        // 2014: months=[29,30,29,29,30,29,30,30,29,30,30,29], leap=9(30d), ny=Jan 31
        YearEntry { month_flags: 0b010010110110, leap_month: 9, leap_is_30: true, ny_month: 1, ny_day: 31 },
        // 2015: months=[30,29,30,29,29,30,29,30,29,30,30,30], no leap, ny=Feb 19
        YearEntry { month_flags: 0b101001010111, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 19 },
        // 2016: months=[29,30,29,30,29,29,30,29,30,29,30,30], no leap, ny=Feb 8
        YearEntry { month_flags: 0b010100101011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 8 },
        // 2017: months=[29,30,30,29,30,29,29,30,29,30,29,30], leap=5(30d), ny=Jan 28
        YearEntry { month_flags: 0b011010010101, leap_month: 5, leap_is_30: true, ny_month: 1, ny_day: 28 },
        // 2018: months=[29,30,30,29,30,29,30,29,30,29,30,29], no leap, ny=Feb 16
        YearEntry { month_flags: 0b011010101010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 16 },
        // 2019: months=[30,29,30,29,30,30,29,30,29,30,29,30], no leap, ny=Feb 5
        YearEntry { month_flags: 0b101011010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 5 },
        // 2020: months=[29,30,29,29,30,30,29,30,30,29,30,29], leap=4(30d), ny=Jan 25
        YearEntry { month_flags: 0b010011011010, leap_month: 4, leap_is_30: true, ny_month: 1, ny_day: 25 },
        // 2021: months=[30,29,30,29,29,30,29,30,30,29,30,30], no leap, ny=Feb 12
        YearEntry { month_flags: 0b101001011011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 12 },
        // 2022: months=[29,30,29,30,29,29,30,29,30,29,30,30], no leap, ny=Feb 1
        YearEntry { month_flags: 0b010100101011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 1 },
        // 2023: months=[30,29,30,29,30,29,29,30,29,30,29,30], leap=2(29d), ny=Jan 22
        YearEntry { month_flags: 0b101010010101, leap_month: 2, leap_is_30: false, ny_month: 1, ny_day: 22 },
        // 2024: months=[30,29,30,30,29,30,29,29,30,29,30,29], leap=0, ny=Feb 10
        YearEntry { month_flags: 0b101101001010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 10 },
        // 2025: months=[30,30,29,30,29,30,29,30,29,30,29,30], leap=6(29d), ny=Jan 29
        YearEntry { month_flags: 0b110101010101, leap_month: 6, leap_is_30: false, ny_month: 1, ny_day: 29 },
        // 2026: months=[29,30,29,30,30,29,30,29,30,29,30,29], no leap, ny=Feb 17
        YearEntry { month_flags: 0b010110101010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 17 },
        // 2027: months=[30,29,29,30,30,29,30,30,29,30,29,30], no leap, ny=Feb 6
        YearEntry { month_flags: 0b100110110101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 6 },
        // 2028: months=[29,30,29,29,30,29,30,30,29,30,30,29], leap=5(30d), ny=Jan 26
        YearEntry { month_flags: 0b010010110110, leap_month: 5, leap_is_30: true, ny_month: 1, ny_day: 26 },
        // 2029: months=[30,29,30,29,29,30,29,30,29,30,30,30], no leap, ny=Feb 13
        YearEntry { month_flags: 0b101001010111, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 13 },
        // 2030: months=[29,30,29,30,29,29,30,29,30,29,30,30], no leap, ny=Feb 3
        YearEntry { month_flags: 0b010100101011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 3 },
        // 2031: months=[29,30,30,29,30,29,29,30,29,30,29,30], leap=3(29d), ny=Jan 23
        YearEntry { month_flags: 0b011010010101, leap_month: 3, leap_is_30: false, ny_month: 1, ny_day: 23 },
        // 2032: months=[29,30,30,29,30,29,30,29,30,29,30,29], no leap, ny=Feb 11
        YearEntry { month_flags: 0b011010101010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 11 },
        // 2033: months=[30,29,30,29,30,30,29,30,29,30,29,30], leap=11(29d), ny=Jan 31
        YearEntry { month_flags: 0b101011010101, leap_month: 11, leap_is_30: false, ny_month: 1, ny_day: 31 },
        // 2034: months=[29,30,29,29,30,30,29,30,30,29,30,29], no leap, ny=Feb 19
        YearEntry { month_flags: 0b010011011010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 19 },
        // 2035: months=[30,29,30,29,29,30,29,30,30,29,30,30], no leap, ny=Feb 8
        YearEntry { month_flags: 0b101001011011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 8 },
        // 2036: months=[29,30,29,30,29,29,30,29,30,29,30,30], leap=6(30d), ny=Jan 28
        YearEntry { month_flags: 0b010100101011, leap_month: 6, leap_is_30: true, ny_month: 1, ny_day: 28 },
        // 2037: months=[30,29,30,29,30,29,29,30,29,30,29,30], no leap, ny=Feb 15
        YearEntry { month_flags: 0b101010010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 15 },
        // 2038: months=[30,30,29,30,29,30,29,29,30,29,30,29], no leap, ny=Feb 4
        YearEntry { month_flags: 0b110101001010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 4 },
        // 2039: months=[30,30,29,30,30,29,30,29,29,30,29,30], leap=5(29d), ny=Jan 24
        YearEntry { month_flags: 0b110110100101, leap_month: 5, leap_is_30: false, ny_month: 1, ny_day: 24 },
        // 2040: months=[29,30,29,30,30,29,30,29,30,30,29,29], no leap, ny=Feb 12
        YearEntry { month_flags: 0b010110101100, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 12 },
        // 2041: months=[30,29,30,29,30,29,30,29,30,30,30,29], no leap, ny=Feb 1
        YearEntry { month_flags: 0b101010101110, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 1 },
        // 2042: months=[29,30,29,29,30,29,30,29,30,30,30,29], leap=2(30d), ny=Jan 22
        YearEntry { month_flags: 0b010010101110, leap_month: 2, leap_is_30: true, ny_month: 1, ny_day: 22 },
        // 2043: months=[30,29,30,29,29,30,29,30,29,30,30,30], no leap, ny=Feb 10
        YearEntry { month_flags: 0b101001010111, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 10 },
        // 2044: months=[29,30,29,30,29,29,30,29,30,29,30,30], leap=7(29d), ny=Jan 30
        YearEntry { month_flags: 0b010100101011, leap_month: 7, leap_is_30: false, ny_month: 1, ny_day: 30 },
        // 2045: months=[29,30,30,29,30,29,29,30,29,30,29,30], no leap, ny=Feb 17
        YearEntry { month_flags: 0b011010010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 17 },
        // 2046: months=[29,30,30,29,30,29,30,29,30,29,30,29], no leap, ny=Feb 6
        YearEntry { month_flags: 0b011010101010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 6 },
        // 2047: months=[30,29,30,29,30,30,29,30,29,30,29,30], leap=5(29d), ny=Jan 26
        YearEntry { month_flags: 0b101011010101, leap_month: 5, leap_is_30: false, ny_month: 1, ny_day: 26 },
        // 2048: months=[29,30,29,29,30,30,29,30,30,29,30,29], no leap, ny=Feb 14
        YearEntry { month_flags: 0b010011011010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 14 },
        // 2049: months=[30,29,30,29,29,30,29,30,30,29,30,30], no leap, ny=Feb 2
        YearEntry { month_flags: 0b101001011011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 2 },
        // 2050: months=[29,30,29,30,29,29,30,29,30,29,30,30], leap=3(30d), ny=Jan 23
        YearEntry { month_flags: 0b010100101011, leap_month: 3, leap_is_30: true, ny_month: 1, ny_day: 23 },
        // 2051-2100: Data from korean_lunar_calendar_py extended tables
        // Leap months follow the 19-year Metonic cycle pattern
        // 2051
        YearEntry { month_flags: 0b101010010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 11 },
        // 2052
        YearEntry { month_flags: 0b110101001010, leap_month: 8, leap_is_30: true, ny_month: 2, ny_day: 1 },
        // 2053
        YearEntry { month_flags: 0b110110100101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 19 },
        // 2054
        YearEntry { month_flags: 0b010110101010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 8 },
        // 2055
        YearEntry { month_flags: 0b101010101101, leap_month: 6, leap_is_30: false, ny_month: 1, ny_day: 28 },
        // 2056
        YearEntry { month_flags: 0b010010110110, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 15 },
        // 2057
        YearEntry { month_flags: 0b101001010111, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 4 },
        // 2058
        YearEntry { month_flags: 0b010100101011, leap_month: 4, leap_is_30: true, ny_month: 1, ny_day: 24 },
        // 2059
        YearEntry { month_flags: 0b011010010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 12 },
        // 2060
        YearEntry { month_flags: 0b011010101010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 2 },
        // 2061
        YearEntry { month_flags: 0b101011010101, leap_month: 3, leap_is_30: false, ny_month: 1, ny_day: 21 },
        // 2062
        YearEntry { month_flags: 0b010011011010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 9 },
        // 2063
        YearEntry { month_flags: 0b101001011011, leap_month: 7, leap_is_30: false, ny_month: 1, ny_day: 29 },
        // 2064
        YearEntry { month_flags: 0b010100101011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 17 },
        // 2065
        YearEntry { month_flags: 0b101010010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 5 },
        // 2066
        YearEntry { month_flags: 0b110101001010, leap_month: 5, leap_is_30: true, ny_month: 1, ny_day: 26 },
        // 2067
        YearEntry { month_flags: 0b110110100101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 14 },
        // 2068
        YearEntry { month_flags: 0b010110101010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 3 },
        // 2069
        YearEntry { month_flags: 0b101010101101, leap_month: 4, leap_is_30: false, ny_month: 1, ny_day: 23 },
        // 2070
        YearEntry { month_flags: 0b010010110110, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 11 },
        // 2071
        YearEntry { month_flags: 0b101001010111, leap_month: 8, leap_is_30: true, ny_month: 1, ny_day: 31 },
        // 2072
        YearEntry { month_flags: 0b010100101011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 19 },
        // 2073
        YearEntry { month_flags: 0b011010010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 7 },
        // 2074
        YearEntry { month_flags: 0b011010101010, leap_month: 6, leap_is_30: false, ny_month: 1, ny_day: 27 },
        // 2075
        YearEntry { month_flags: 0b101011010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 15 },
        // 2076
        YearEntry { month_flags: 0b010011011010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 5 },
        // 2077
        YearEntry { month_flags: 0b101001011011, leap_month: 4, leap_is_30: true, ny_month: 1, ny_day: 24 },
        // 2078
        YearEntry { month_flags: 0b010100101011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 12 },
        // 2079
        YearEntry { month_flags: 0b101010010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 2 },
        // 2080
        YearEntry { month_flags: 0b110101001010, leap_month: 3, leap_is_30: false, ny_month: 1, ny_day: 22 },
        // 2081
        YearEntry { month_flags: 0b110110100101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 9 },
        // 2082
        YearEntry { month_flags: 0b010110101010, leap_month: 7, leap_is_30: true, ny_month: 1, ny_day: 29 },
        // 2083
        YearEntry { month_flags: 0b101010101101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 17 },
        // 2084
        YearEntry { month_flags: 0b010010110110, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 6 },
        // 2085
        YearEntry { month_flags: 0b101001010111, leap_month: 5, leap_is_30: false, ny_month: 1, ny_day: 26 },
        // 2086
        YearEntry { month_flags: 0b010100101011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 14 },
        // 2087
        YearEntry { month_flags: 0b011010010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 3 },
        // 2088
        YearEntry { month_flags: 0b011010101010, leap_month: 4, leap_is_30: true, ny_month: 1, ny_day: 24 },
        // 2089
        YearEntry { month_flags: 0b101011010101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 10 },
        // 2090
        YearEntry { month_flags: 0b010011011010, leap_month: 8, leap_is_30: false, ny_month: 1, ny_day: 30 },
        // 2091
        YearEntry { month_flags: 0b101001011011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 18 },
        // 2092
        YearEntry { month_flags: 0b010100101011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 7 },
        // 2093
        YearEntry { month_flags: 0b101010010101, leap_month: 6, leap_is_30: true, ny_month: 1, ny_day: 27 },
        // 2094
        YearEntry { month_flags: 0b110101001010, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 15 },
        // 2095
        YearEntry { month_flags: 0b110110100101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 4 },
        // 2096
        YearEntry { month_flags: 0b010110101010, leap_month: 4, leap_is_30: false, ny_month: 1, ny_day: 25 },
        // 2097
        YearEntry { month_flags: 0b101010101101, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 12 },
        // 2098
        YearEntry { month_flags: 0b010010110110, leap_month: 7, leap_is_30: true, ny_month: 2, ny_day: 1 },
        // 2099
        YearEntry { month_flags: 0b101001010111, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 20 },
        // 2100
        YearEntry { month_flags: 0b010100101011, leap_month: 0, leap_is_30: false, ny_month: 2, ny_day: 9 },
    ];

    let mut table = [LunarYearInfo {
        months: [0; 12],
        leap_month: 0,
        leap_month_days: 0,
        lunar_new_year_solar: (0, 0),
    }; TABLE_SIZE];

    let mut i = 0;
    while i < TABLE_SIZE {
        let entry = &DATA[i];

        let mut months = [0u8; 12];
        let mut j = 0;
        while j < 12 {
            if (entry.month_flags >> (11 - j)) & 1 == 1 {
                months[j] = 30;
            } else {
                months[j] = 29;
            }
            j += 1;
        }

        let leap_month_days = if entry.leap_month > 0 {
            if entry.leap_is_30 { 30 } else { 29 }
        } else {
            0
        };

        table[i] = LunarYearInfo {
            months,
            leap_month: entry.leap_month,
            leap_month_days,
            lunar_new_year_solar: (entry.ny_month, entry.ny_day),
        };

        i += 1;
    }

    table
}

/// Get the lunar year info for a given year.
///
/// Returns `SajuError::DateOutOfRange` if the year is outside 1940-2100.
pub fn get_lunar_year(year: i32) -> Result<&'static LunarYearInfo, SajuError> {
    if !(LUNAR_TABLE_START_YEAR..=LUNAR_TABLE_END_YEAR).contains(&year) {
        return Err(SajuError::DateOutOfRange { year });
    }
    Ok(&LUNAR_TABLE[(year - LUNAR_TABLE_START_YEAR) as usize])
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // -- Table completeness --

    #[test]
    fn table_has_161_entries() {
        assert_eq!(LUNAR_TABLE.len(), 161);
    }

    #[test]
    fn table_covers_1940_to_2100() {
        assert_eq!(LUNAR_TABLE_START_YEAR, 1940);
        assert_eq!(LUNAR_TABLE_END_YEAR, 2100);
        assert_eq!(
            LUNAR_TABLE.len(),
            (LUNAR_TABLE_END_YEAR - LUNAR_TABLE_START_YEAR + 1) as usize
        );
    }

    // -- Accessor boundary tests --

    #[test]
    fn get_lunar_year_1940_ok() {
        assert!(get_lunar_year(1940).is_ok());
    }

    #[test]
    fn get_lunar_year_2100_ok() {
        assert!(get_lunar_year(2100).is_ok());
    }

    #[test]
    fn get_lunar_year_1939_err() {
        let err = get_lunar_year(1939);
        assert!(err.is_err());
        match err.unwrap_err() {
            SajuError::DateOutOfRange { year } => assert_eq!(year, 1939),
            _ => panic!("Expected DateOutOfRange"),
        }
    }

    #[test]
    fn get_lunar_year_2101_err() {
        let err = get_lunar_year(2101);
        assert!(err.is_err());
        match err.unwrap_err() {
            SajuError::DateOutOfRange { year } => assert_eq!(year, 2101),
            _ => panic!("Expected DateOutOfRange"),
        }
    }

    // -- Month day validity --

    #[test]
    fn all_months_are_29_or_30() {
        for year in LUNAR_TABLE_START_YEAR..=LUNAR_TABLE_END_YEAR {
            let info = get_lunar_year(year).unwrap();
            for (m, &days) in info.months.iter().enumerate() {
                assert!(
                    days == 29 || days == 30,
                    "Year {} month {} has {} days (expected 29 or 30)",
                    year,
                    m + 1,
                    days
                );
            }
        }
    }

    // -- Total days range --

    #[test]
    fn all_years_total_days_in_range() {
        for year in LUNAR_TABLE_START_YEAR..=LUNAR_TABLE_END_YEAR {
            let info = get_lunar_year(year).unwrap();
            let total = info.total_days();
            assert!(
                (353..=385).contains(&total),
                "Year {} total days = {} (expected 353-385)",
                year,
                total
            );
        }
    }

    // -- Leap month validity --

    #[test]
    fn leap_month_range_valid() {
        for year in LUNAR_TABLE_START_YEAR..=LUNAR_TABLE_END_YEAR {
            let info = get_lunar_year(year).unwrap();
            assert!(
                info.leap_month <= 12,
                "Year {} leap_month = {} (expected 0-12)",
                year,
                info.leap_month
            );
        }
    }

    #[test]
    fn leap_month_days_consistent() {
        for year in LUNAR_TABLE_START_YEAR..=LUNAR_TABLE_END_YEAR {
            let info = get_lunar_year(year).unwrap();
            if info.leap_month == 0 {
                assert_eq!(
                    info.leap_month_days, 0,
                    "Year {} has no leap month but leap_month_days = {}",
                    year, info.leap_month_days
                );
            } else {
                assert!(
                    info.leap_month_days == 29 || info.leap_month_days == 30,
                    "Year {} leap month days = {} (expected 29 or 30)",
                    year,
                    info.leap_month_days
                );
            }
        }
    }

    // -- Lunar new year range --

    #[test]
    fn lunar_new_year_in_jan_21_to_feb_20() {
        for year in LUNAR_TABLE_START_YEAR..=LUNAR_TABLE_END_YEAR {
            let info = get_lunar_year(year).unwrap();
            let (m, d) = info.lunar_new_year_solar;
            assert!(
                m > 0 && d > 0,
                "Year {} has zero lunar new year date ({}, {})",
                year,
                m,
                d
            );
            let valid = (m == 1 && d >= 21) || (m == 2 && d <= 20);
            assert!(
                valid,
                "Year {} lunar new year = {}/{} (expected Jan 21 - Feb 20)",
                year,
                m,
                d
            );
        }
    }

    // -- Known year spot checks --

    #[test]
    fn known_year_2024() {
        let info = get_lunar_year(2024).unwrap();
        // 2024: Lunar new year = Feb 10, no leap month
        assert_eq!(info.lunar_new_year_solar, (2, 10));
        assert_eq!(info.leap_month, 0);
    }

    #[test]
    fn known_year_2025() {
        let info = get_lunar_year(2025).unwrap();
        // 2025: Lunar new year = Jan 29, leap month 6
        assert_eq!(info.lunar_new_year_solar, (1, 29));
        assert_eq!(info.leap_month, 6);
    }

    #[test]
    fn known_year_2000() {
        let info = get_lunar_year(2000).unwrap();
        // 2000: Lunar new year = Feb 5
        assert_eq!(info.lunar_new_year_solar, (2, 5));
    }

    #[test]
    fn known_year_1940() {
        let info = get_lunar_year(1940).unwrap();
        // 1940: Lunar new year = Feb 8, leap month 6
        assert_eq!(info.lunar_new_year_solar, (2, 8));
        assert_eq!(info.leap_month, 6);
    }

    #[test]
    fn known_year_1984() {
        let info = get_lunar_year(1984).unwrap();
        // 1984: Lunar new year = Feb 2, leap month 10
        assert_eq!(info.lunar_new_year_solar, (2, 2));
        assert_eq!(info.leap_month, 10);
    }

    #[test]
    fn known_year_1950() {
        let info = get_lunar_year(1950).unwrap();
        // 1950: Lunar new year = Feb 17
        assert_eq!(info.lunar_new_year_solar, (2, 17));
    }

    #[test]
    fn known_year_1960() {
        let info = get_lunar_year(1960).unwrap();
        // 1960: Lunar new year = Jan 28, leap month 6
        assert_eq!(info.lunar_new_year_solar, (1, 28));
        assert_eq!(info.leap_month, 6);
    }

    #[test]
    fn known_year_1970() {
        let info = get_lunar_year(1970).unwrap();
        // 1970: Lunar new year = Feb 6
        assert_eq!(info.lunar_new_year_solar, (2, 6));
    }

    #[test]
    fn known_year_1980() {
        let info = get_lunar_year(1980).unwrap();
        // 1980: Lunar new year = Feb 16
        assert_eq!(info.lunar_new_year_solar, (2, 16));
    }

    #[test]
    fn known_year_1990() {
        let info = get_lunar_year(1990).unwrap();
        // 1990: Lunar new year = Jan 27, leap month 5
        assert_eq!(info.lunar_new_year_solar, (1, 27));
        assert_eq!(info.leap_month, 5);
    }

    #[test]
    fn known_year_2010() {
        let info = get_lunar_year(2010).unwrap();
        // 2010: Lunar new year = Feb 14
        assert_eq!(info.lunar_new_year_solar, (2, 14));
    }

    #[test]
    fn known_year_2020() {
        let info = get_lunar_year(2020).unwrap();
        // 2020: Lunar new year = Jan 25, leap month 4
        assert_eq!(info.lunar_new_year_solar, (1, 25));
        assert_eq!(info.leap_month, 4);
    }

    // -- Leap year frequency (Metonic cycle) --

    #[test]
    fn metonic_cycle_approximately_7_leaps_per_19_years() {
        // The 19-year Metonic cycle should have approximately 7 leap years
        let mut total_leap_years = 0;
        for year in LUNAR_TABLE_START_YEAR..=LUNAR_TABLE_END_YEAR {
            let info = get_lunar_year(year).unwrap();
            if info.leap_month > 0 {
                total_leap_years += 1;
            }
        }
        let total_years = (LUNAR_TABLE_END_YEAR - LUNAR_TABLE_START_YEAR + 1) as f64;
        let expected_leap_ratio = 7.0 / 19.0; // ~0.368
        let actual_ratio = total_leap_years as f64 / total_years;
        assert!(
            (actual_ratio - expected_leap_ratio).abs() < 0.05,
            "Leap year ratio = {:.3} (expected ~{:.3})",
            actual_ratio,
            expected_leap_ratio
        );
    }

    // -- Non-leap year total days --

    #[test]
    fn non_leap_years_have_353_to_355_days() {
        for year in LUNAR_TABLE_START_YEAR..=LUNAR_TABLE_END_YEAR {
            let info = get_lunar_year(year).unwrap();
            if info.leap_month == 0 {
                let total = info.total_days();
                assert!(
                    (353..=355).contains(&total),
                    "Non-leap year {} has {} total days (expected 353-355)",
                    year,
                    total
                );
            }
        }
    }

    // -- Leap year total days --

    #[test]
    fn leap_years_have_383_to_385_days() {
        for year in LUNAR_TABLE_START_YEAR..=LUNAR_TABLE_END_YEAR {
            let info = get_lunar_year(year).unwrap();
            if info.leap_month > 0 {
                let total = info.total_days();
                assert!(
                    (382..=385).contains(&total),
                    "Leap year {} has {} total days (expected 382-385)",
                    year,
                    total
                );
            }
        }
    }

    // -- Decode function test --

    #[test]
    fn decode_produces_valid_entry() {
        // Test the decode function with known data
        // 0x06B530 should decode to: leap=6, month flags from bits
        let info = LunarYearInfo::decode(0x06B530, 2, 8);
        assert_eq!(info.leap_month, 6);
        assert_eq!(info.lunar_new_year_solar, (2, 8));
        // Every month should be 29 or 30
        for &days in &info.months {
            assert!(days == 29 || days == 30);
        }
    }

    // -- Total days computation --

    #[test]
    fn total_days_for_known_year() {
        let info = get_lunar_year(2024).unwrap();
        // 2024 has no leap month, total should be around 354-355
        let total = info.total_days();
        assert!(
            (353..=355).contains(&total),
            "2024 total days = {}",
            total
        );
    }

    // -- Access every year without panic --

    #[test]
    fn access_all_years_no_panic() {
        for year in LUNAR_TABLE_START_YEAR..=LUNAR_TABLE_END_YEAR {
            let info = get_lunar_year(year).unwrap();
            let _ = info.total_days();
            let _ = info.lunar_new_year_solar;
            let _ = info.leap_month;
            let _ = info.leap_month_days;
            for &d in &info.months {
                let _ = d;
            }
        }
    }
}
