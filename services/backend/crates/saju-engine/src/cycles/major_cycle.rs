//! 대운 (Major Luck Cycle) calculation.
//!
//! The 대운 is the most complex fortune cycle because it depends on:
//! - Gender (성별)
//! - Birth year stem's yin-yang (양년/음년)
//! - Distance to nearest 절기 boundary (for start age)
//! - Month pillar (for GanZhi sequence base)
//!
//! # Direction Rule (순행/역행)
//! - 양년남 (Yang year + Male) or 음년여 (Yin year + Female) = Forward (순행)
//! - 음년남 (Yin year + Male) or 양년여 (Yang year + Female) = Reverse (역행)
//!
//! # Start Age
//! Days from birth to nearest 절기 boundary (forward or reverse) / 3, rounded.
//!
//! # GanZhi Sequence
//! Advances from month pillar in forward or reverse direction through the 60-cycle.

use chrono::NaiveDate;

use crate::calendar::solar_terms::{
    get_solar_terms, SOLAR_TERMS_END_YEAR, SOLAR_TERMS_START_YEAR,
};
use crate::calendar::types::{FourPillars, GanZhi, SajuError, YinYang};

use super::types::{CycleDirection, Gender, MajorCycle};

/// Determine the 대운 direction from year stem's yin-yang and gender.
///
/// - Yang year + Male = Forward (순행)
/// - Yin year + Female = Forward (순행)
/// - Yin year + Male = Reverse (역행)
/// - Yang year + Female = Reverse (역행)
pub fn determine_direction(year_stem_yinyang: YinYang, gender: Gender) -> CycleDirection {
    match (year_stem_yinyang, gender) {
        (YinYang::Yang, Gender::Male) | (YinYang::Yin, Gender::Female) => CycleDirection::Forward,
        (YinYang::Yin, Gender::Male) | (YinYang::Yang, Gender::Female) => CycleDirection::Reverse,
    }
}

/// Calculate 대운 start age from days to nearest 절기 boundary.
///
/// Traditional formula: start_age = days / 3.
/// - remainder == 0: exact
/// - remainder >= 2: round up
/// - remainder == 1: round down
/// - Minimum start_age = 1 (never 0 for 대운)
fn calculate_start_age(days_to_boundary: i64) -> u8 {
    let days = days_to_boundary.unsigned_abs();
    let quotient = days / 3;
    let remainder = days % 3;
    let age = if remainder >= 2 {
        quotient + 1
    } else {
        quotient
    };
    // Clamp: minimum 1, maximum 255 (u8)
    age.clamp(1, 255) as u8
}

/// Convert a (month, day, hour, minute) tuple from the solar terms table
/// into a NaiveDateTime for arithmetic.
fn term_to_datetime(year: i32, month: u8, day: u8, hour: u8, minute: u8) -> chrono::NaiveDateTime {
    let date = NaiveDate::from_ymd_opt(year, month as u32, day as u32)
        .expect("invalid date from solar terms table");
    let time = chrono::NaiveTime::from_hms_opt(hour as u32, minute as u32, 0)
        .expect("invalid time from solar terms table");
    chrono::NaiveDateTime::new(date, time)
}

/// Find the days from birth to the relevant 절기 boundary based on direction.
///
/// - Forward: count days from birth to the NEXT 절기 boundary
/// - Reverse: count days from the PREVIOUS 절기 boundary to birth
fn days_to_jeolgi_boundary(
    birth_datetime: chrono::NaiveDateTime,
    solar_year: i32,
    solar_month: u8,
    solar_day: u8,
    birth_hour: u8,
    birth_minute: u8,
    direction: CycleDirection,
) -> Result<i64, SajuError> {
    // We need to find which 절기 the birth falls in, and then determine
    // the previous and next 절기 boundaries.

    let birth_comparable =
        (solar_month as u32) * 1_000_000
            + (solar_day as u32) * 10_000
            + (birth_hour as u32) * 100
            + (birth_minute as u32);

    let terms = get_solar_terms(solar_year)?;

    // Find the matched term index (last term at or before birth datetime)
    let mut matched_idx: Option<usize> = None;
    for i in (0..12).rev() {
        let t = terms.terms[i];
        let t_val = (t.0 as u32) * 1_000_000
            + (t.1 as u32) * 10_000
            + (t.2 as u32) * 100
            + (t.3 as u32);
        if birth_comparable >= t_val {
            matched_idx = Some(i);
            break;
        }
    }

    match direction {
        CycleDirection::Forward => {
            // Find NEXT 절기 after birth
            let next_term_datetime = if let Some(idx) = matched_idx {
                if idx < 11 {
                    // Next term is in the same year
                    let nt = terms.terms[idx + 1];
                    term_to_datetime(solar_year, nt.0, nt.1, nt.2, nt.3)
                } else {
                    // idx == 11 (대설, last term of year): next is 소한 of next year
                    if solar_year + 1 > SOLAR_TERMS_END_YEAR {
                        return Err(SajuError::DateOutOfRange {
                            year: solar_year + 1,
                        });
                    }
                    let next_terms = get_solar_terms(solar_year + 1)?;
                    let nt = next_terms.terms[0]; // 소한
                    term_to_datetime(solar_year + 1, nt.0, nt.1, nt.2, nt.3)
                }
            } else {
                // Birth is before 소한 of the year, so next term IS 소한
                let nt = terms.terms[0];
                term_to_datetime(solar_year, nt.0, nt.1, nt.2, nt.3)
            };

            let diff = next_term_datetime - birth_datetime;
            Ok(diff.num_days())
        }
        CycleDirection::Reverse => {
            // Find PREVIOUS 절기 at or before birth
            let prev_term_datetime = if let Some(idx) = matched_idx {
                let pt = terms.terms[idx];
                term_to_datetime(solar_year, pt.0, pt.1, pt.2, pt.3)
            } else {
                // Birth is before 소한 of the year, so previous is 대설 of previous year
                if solar_year - 1 < SOLAR_TERMS_START_YEAR {
                    return Err(SajuError::DateOutOfRange {
                        year: solar_year - 1,
                    });
                }
                let prev_terms = get_solar_terms(solar_year - 1)?;
                let pt = prev_terms.terms[11]; // 대설
                term_to_datetime(solar_year - 1, pt.0, pt.1, pt.2, pt.3)
            };

            let diff = birth_datetime - prev_term_datetime;
            Ok(diff.num_days())
        }
    }
}

/// Generate the 대운 GanZhi sequence from the month pillar.
///
/// - Forward: 1st 대운 = month_pillar.index() + 1, 2nd = +2, ...
/// - Reverse: 1st 대운 = month_pillar.index() - 1, 2nd = -2, ...
fn generate_major_cycle_sequence(
    month_pillar: GanZhi,
    direction: CycleDirection,
    start_age: u8,
    count: u8,
) -> Vec<MajorCycle> {
    let base_idx = month_pillar.index() as isize;
    let mut cycles = Vec::with_capacity(count as usize);

    for i in 1..=(count as isize) {
        let offset = match direction {
            CycleDirection::Forward => i,
            CycleDirection::Reverse => -i,
        };
        let idx = ((base_idx + offset) % 60 + 60) as usize % 60;
        let ganzhi = GanZhi::from_index(idx);

        let age_offset = (i as u8 - 1) * 10;
        let cycle_start_age = start_age.saturating_add(age_offset);
        let cycle_end_age = cycle_start_age.saturating_add(9);

        cycles.push(MajorCycle {
            ganzhi,
            start_age: cycle_start_age,
            end_age: cycle_end_age,
            sequence: i as u8,
        });
    }

    cycles
}

/// Calculate 대운 (major luck cycles) from birth data.
///
/// # Parameters
/// - `pillars`: The computed four pillars
/// - `gender`: Male or Female
/// - `solar_date`: The solar birth date
/// - `birth_hour`: Birth hour (0-23)
/// - `birth_minute`: Birth minute (0-59)
///
/// # Returns
/// Vec of MajorCycle (8 entries) + CycleDirection + start_age
pub fn calculate_major_cycles(
    pillars: &FourPillars,
    gender: Gender,
    solar_date: NaiveDate,
    birth_hour: u8,
    birth_minute: u8,
) -> Result<(Vec<MajorCycle>, CycleDirection, u8), SajuError> {
    // Step 1: Determine direction from year stem yin-yang + gender
    let year_yinyang = pillars.year.stem.yinyang();
    let direction = determine_direction(year_yinyang, gender);

    // Step 2: Calculate start age
    let birth_datetime = {
        let time =
            chrono::NaiveTime::from_hms_opt(birth_hour as u32, birth_minute as u32, 0).unwrap();
        chrono::NaiveDateTime::new(solar_date, time)
    };

    let solar_year = solar_date.year();
    let solar_month = solar_date.month() as u8;
    let solar_day = solar_date.day() as u8;

    let days = days_to_jeolgi_boundary(
        birth_datetime,
        solar_year,
        solar_month,
        solar_day,
        birth_hour,
        birth_minute,
        direction,
    )?;

    let start_age = calculate_start_age(days);

    // Step 3: Generate 8 대운 periods
    let major_cycles =
        generate_major_cycle_sequence(pillars.month, direction, start_age, 8);

    Ok((major_cycles, direction, start_age))
}

use chrono::Datelike;
