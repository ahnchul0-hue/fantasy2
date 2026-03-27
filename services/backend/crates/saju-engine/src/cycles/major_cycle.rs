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

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::types::{HeavenlyStem, YinYang};
    use crate::pillars::{
        calculate_month_pillar, calculate_year_pillar, day_pillar::calculate_day_pillar,
        hour_pillar::calculate_hour_pillar,
    };
    use crate::calendar::solar_terms::determine_saju_month;
    use crate::pillars::day_pillar::effective_date_for_yajasi;

    /// Helper: compute FourPillars for a given date/time
    fn make_pillars(year: i32, month: u32, day: u32, hour: u8, minute: u8) -> FourPillars {
        let birth_date = NaiveDate::from_ymd_opt(year, month, day).unwrap();
        let effective_date = effective_date_for_yajasi(birth_date, hour);
        let (saju_month, _saju_year) = determine_saju_month(
            effective_date.year(),
            effective_date.month() as u8,
            effective_date.day() as u8,
            hour,
            minute,
        )
        .unwrap();
        let year_pillar = calculate_year_pillar(effective_date, hour, minute).unwrap();
        let month_pillar = calculate_month_pillar(year_pillar.stem, saju_month);
        let day_pillar = calculate_day_pillar(effective_date);
        let hour_pillar = calculate_hour_pillar(day_pillar.stem, hour);
        FourPillars {
            year: year_pillar,
            month: month_pillar,
            day: day_pillar,
            hour: Some(hour_pillar),
        }
    }

    // =========================================================================
    // 1. Direction tests (all 4 combinations + extended cases)
    // =========================================================================

    #[test]
    fn direction_yang_male_is_forward() {
        // 甲 (Yang) + Male = Forward
        assert_eq!(
            determine_direction(YinYang::Yang, Gender::Male),
            CycleDirection::Forward
        );
    }

    #[test]
    fn direction_yang_female_is_reverse() {
        // 甲 (Yang) + Female = Reverse
        assert_eq!(
            determine_direction(YinYang::Yang, Gender::Female),
            CycleDirection::Reverse
        );
    }

    #[test]
    fn direction_yin_male_is_reverse() {
        // 乙 (Yin) + Male = Reverse
        assert_eq!(
            determine_direction(YinYang::Yin, Gender::Male),
            CycleDirection::Reverse
        );
    }

    #[test]
    fn direction_yin_female_is_forward() {
        // 乙 (Yin) + Female = Forward
        assert_eq!(
            determine_direction(YinYang::Yin, Gender::Female),
            CycleDirection::Forward
        );
    }

    #[test]
    fn direction_from_real_year_gap_ja_male() {
        // 甲子년(1984) Male -> year stem 甲 = Yang -> Forward
        let pillars = make_pillars(1984, 2, 5, 8, 0);
        assert_eq!(pillars.year.stem, HeavenlyStem::Gap);
        assert_eq!(pillars.year.stem.yinyang(), YinYang::Yang);
        let dir = determine_direction(pillars.year.stem.yinyang(), Gender::Male);
        assert_eq!(dir, CycleDirection::Forward);
    }

    #[test]
    fn direction_from_real_year_gap_ja_female() {
        // 甲子년(1984) Female -> year stem 甲 = Yang -> Reverse
        let pillars = make_pillars(1984, 2, 5, 8, 0);
        let dir = determine_direction(pillars.year.stem.yinyang(), Gender::Female);
        assert_eq!(dir, CycleDirection::Reverse);
    }

    #[test]
    fn direction_gyeong_jin_male() {
        // 庚辰년(2000) Male -> year stem 庚 = Yang -> Forward
        let pillars = make_pillars(2000, 6, 15, 14, 0);
        assert_eq!(pillars.year.stem, HeavenlyStem::Gyeong);
        assert_eq!(pillars.year.stem.yinyang(), YinYang::Yang);
        let dir = determine_direction(pillars.year.stem.yinyang(), Gender::Male);
        assert_eq!(dir, CycleDirection::Forward);
    }

    #[test]
    fn direction_eul_chuk_female() {
        // 乙丑년(1985, after 입춘) Female -> year stem 乙 = Yin -> Forward
        let pillars = make_pillars(1985, 3, 1, 10, 0);
        assert_eq!(pillars.year.stem, HeavenlyStem::Eul);
        assert_eq!(pillars.year.stem.yinyang(), YinYang::Yin);
        let dir = determine_direction(pillars.year.stem.yinyang(), Gender::Female);
        assert_eq!(dir, CycleDirection::Forward);
    }

    // =========================================================================
    // 2. Start age calculation tests
    // =========================================================================

    #[test]
    fn start_age_exact_division() {
        // 15 days / 3 = 5, remainder 0 -> 5
        assert_eq!(calculate_start_age(15), 5);
    }

    #[test]
    fn start_age_remainder_1_rounds_down() {
        // 16 days / 3 = 5 remainder 1 -> 5 (round down)
        assert_eq!(calculate_start_age(16), 5);
    }

    #[test]
    fn start_age_remainder_2_rounds_up() {
        // 17 days / 3 = 5 remainder 2 -> 6 (round up)
        assert_eq!(calculate_start_age(17), 6);
    }

    #[test]
    fn start_age_1_day_clamps_to_1() {
        // 1 day / 3 = 0 remainder 1 -> 0, clamped to 1
        assert_eq!(calculate_start_age(1), 1);
    }

    #[test]
    fn start_age_0_days_clamps_to_1() {
        // 0 days / 3 = 0, clamped to 1
        assert_eq!(calculate_start_age(0), 1);
    }

    #[test]
    fn start_age_2_days_clamps_to_1() {
        // 2 days / 3 = 0 remainder 2 -> 1
        assert_eq!(calculate_start_age(2), 1);
    }

    #[test]
    fn start_age_30_days() {
        // 30 days / 3 = 10
        assert_eq!(calculate_start_age(30), 10);
    }

    #[test]
    fn start_age_3_days() {
        // 3 days / 3 = 1
        assert_eq!(calculate_start_age(3), 1);
    }

    // =========================================================================
    // 3. GanZhi sequence tests
    // =========================================================================

    #[test]
    fn sequence_gap_ja_forward() {
        // Month pillar 甲子(index=0), Forward -> [乙丑(1), 丙寅(2), 丁卯(3), ...]
        let month_pillar = GanZhi::from_index(0);
        let cycles = generate_major_cycle_sequence(month_pillar, CycleDirection::Forward, 5, 8);

        assert_eq!(cycles.len(), 8);
        assert_eq!(cycles[0].ganzhi.index(), 1);  // 乙丑
        assert_eq!(cycles[1].ganzhi.index(), 2);  // 丙寅
        assert_eq!(cycles[2].ganzhi.index(), 3);  // 丁卯
        assert_eq!(cycles[3].ganzhi.index(), 4);  // 戊辰
        assert_eq!(cycles[4].ganzhi.index(), 5);  // 己巳
        assert_eq!(cycles[5].ganzhi.index(), 6);  // 庚午
        assert_eq!(cycles[6].ganzhi.index(), 7);  // 辛未
        assert_eq!(cycles[7].ganzhi.index(), 8);  // 壬申
    }

    #[test]
    fn sequence_gap_ja_reverse() {
        // Month pillar 甲子(index=0), Reverse -> [癸亥(59), 壬戌(58), 辛酉(57), ...]
        let month_pillar = GanZhi::from_index(0);
        let cycles = generate_major_cycle_sequence(month_pillar, CycleDirection::Reverse, 5, 8);

        assert_eq!(cycles.len(), 8);
        assert_eq!(cycles[0].ganzhi.index(), 59); // 癸亥
        assert_eq!(cycles[1].ganzhi.index(), 58); // 壬戌
        assert_eq!(cycles[2].ganzhi.index(), 57); // 辛酉
        assert_eq!(cycles[3].ganzhi.index(), 56); // 庚申
    }

    #[test]
    fn sequence_byeong_in_forward() {
        // Month pillar 丙寅(index=2), Forward -> [丁卯(3), 戊辰(4), 己巳(5), ...]
        let month_pillar = GanZhi::from_index(2);
        let cycles = generate_major_cycle_sequence(month_pillar, CycleDirection::Forward, 10, 8);

        assert_eq!(cycles[0].ganzhi.index(), 3);  // 丁卯
        assert_eq!(cycles[1].ganzhi.index(), 4);  // 戊辰
        assert_eq!(cycles[2].ganzhi.index(), 5);  // 己巳
    }

    #[test]
    fn sequence_byeong_in_reverse() {
        // Month pillar 丙寅(index=2), Reverse -> [乙丑(1), 甲子(0), 癸亥(59), ...]
        let month_pillar = GanZhi::from_index(2);
        let cycles = generate_major_cycle_sequence(month_pillar, CycleDirection::Reverse, 10, 8);

        assert_eq!(cycles[0].ganzhi.index(), 1);  // 乙丑
        assert_eq!(cycles[1].ganzhi.index(), 0);  // 甲子
        assert_eq!(cycles[2].ganzhi.index(), 59); // 癸亥
    }

    #[test]
    fn sequence_eul_chuk_reverse() {
        // Month pillar 乙丑(index=1), Reverse -> [甲子(0), 癸亥(59), ...]
        let month_pillar = GanZhi::from_index(1);
        let cycles = generate_major_cycle_sequence(month_pillar, CycleDirection::Reverse, 3, 8);

        assert_eq!(cycles[0].ganzhi.index(), 0);  // 甲子
        assert_eq!(cycles[1].ganzhi.index(), 59); // 癸亥
        assert_eq!(cycles[2].ganzhi.index(), 58); // 壬戌
    }

    #[test]
    fn sequence_age_ranges() {
        // Start age 5, each period is 10 years
        let month_pillar = GanZhi::from_index(0);
        let cycles = generate_major_cycle_sequence(month_pillar, CycleDirection::Forward, 5, 8);

        assert_eq!(cycles[0].start_age, 5);
        assert_eq!(cycles[0].end_age, 14);
        assert_eq!(cycles[0].sequence, 1);

        assert_eq!(cycles[1].start_age, 15);
        assert_eq!(cycles[1].end_age, 24);
        assert_eq!(cycles[1].sequence, 2);

        assert_eq!(cycles[7].start_age, 75);
        assert_eq!(cycles[7].end_age, 84);
        assert_eq!(cycles[7].sequence, 8);
    }

    #[test]
    fn sequence_count_is_8() {
        let month_pillar = GanZhi::from_index(30);
        let cycles = generate_major_cycle_sequence(month_pillar, CycleDirection::Forward, 3, 8);
        assert_eq!(cycles.len(), 8);
    }

    // =========================================================================
    // 4. Integration tests: calculate_four_pillars -> calculate_major_cycles
    // =========================================================================

    #[test]
    fn integration_1984_02_10_male() {
        // 1984-02-10 08:30 Male
        // Year: 甲子 (Yang) -> Male -> Forward
        let pillars = make_pillars(1984, 2, 10, 8, 30);
        assert_eq!(format!("{}", pillars.year), "甲子");
        assert_eq!(format!("{}", pillars.month), "丙寅");

        let solar_date = NaiveDate::from_ymd_opt(1984, 2, 10).unwrap();
        let (cycles, direction, start_age) =
            calculate_major_cycles(&pillars, Gender::Male, solar_date, 8, 30).unwrap();

        assert_eq!(direction, CycleDirection::Forward);
        assert_eq!(cycles.len(), 8);

        // Forward from month pillar 丙寅(index=2): 1st 대운 = 丁卯(3)
        assert_eq!(cycles[0].ganzhi.index(), 3);
        assert_eq!(format!("{}", cycles[0].ganzhi), "丁卯");

        // start_age should be reasonable (days from birth to 경칩 / 3)
        assert!(start_age >= 1 && start_age <= 30, "start_age={}", start_age);
    }

    #[test]
    fn integration_1990_07_20_female() {
        // 1990-07-20 15:00 Female
        // 1990 after 입춘 -> (1990-4)%60 = 46 -> 庚午
        // Year stem 庚 = Yang -> Female -> Reverse
        let pillars = make_pillars(1990, 7, 20, 15, 0);
        assert_eq!(format!("{}", pillars.year), "庚午");
        assert_eq!(pillars.year.stem, HeavenlyStem::Gyeong);

        let solar_date = NaiveDate::from_ymd_opt(1990, 7, 20).unwrap();
        let (cycles, direction, start_age) =
            calculate_major_cycles(&pillars, Gender::Female, solar_date, 15, 0).unwrap();

        assert_eq!(direction, CycleDirection::Reverse);
        assert_eq!(cycles.len(), 8);

        // Month pillar for 庚 year, saju month around July (after 소서, month 6 未月)
        // 대운 reverses from month pillar
        let month_idx = pillars.month.index();
        assert_eq!(cycles[0].ganzhi.index(), (month_idx + 59) % 60);

        assert!(start_age >= 1, "start_age={}", start_age);
    }

    #[test]
    fn integration_2024_01_01_male() {
        // 2024-01-01 12:00 Male (before 입춘 -> saju year 2023 -> 癸卯)
        // Year stem 癸 = Yin -> Male -> Reverse
        let pillars = make_pillars(2024, 1, 1, 12, 0);
        assert_eq!(format!("{}", pillars.year), "癸卯");
        assert_eq!(pillars.year.stem.yinyang(), YinYang::Yin);

        let solar_date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let (cycles, direction, _start_age) =
            calculate_major_cycles(&pillars, Gender::Male, solar_date, 12, 0).unwrap();

        assert_eq!(direction, CycleDirection::Reverse);
        assert_eq!(cycles.len(), 8);
    }

    #[test]
    fn integration_eul_sa_female_forward() {
        // 1985-06-15 10:00 Female
        // 1985 after 입춘 -> (1985-4)%60 = 1 -> 乙丑
        // Year stem 乙 = Yin -> Female -> Forward
        let pillars = make_pillars(1985, 6, 15, 10, 0);
        assert_eq!(pillars.year.stem, HeavenlyStem::Eul);
        assert_eq!(pillars.year.stem.yinyang(), YinYang::Yin);

        let solar_date = NaiveDate::from_ymd_opt(1985, 6, 15).unwrap();
        let (cycles, direction, _start_age) =
            calculate_major_cycles(&pillars, Gender::Female, solar_date, 10, 0).unwrap();

        assert_eq!(direction, CycleDirection::Forward);
        assert_eq!(cycles.len(), 8);
    }

    // =========================================================================
    // 5. Edge cases
    // =========================================================================

    #[test]
    fn edge_yajasi_23_hour() {
        // Birth at 23:00 (야자시) -> effective date shifts to next day
        // Year/month/day pillar use effective date, 대운 calculation should still work
        let pillars = make_pillars(2024, 3, 15, 23, 30);
        let solar_date = NaiveDate::from_ymd_opt(2024, 3, 15).unwrap();
        let result = calculate_major_cycles(&pillars, Gender::Male, solar_date, 23, 30);
        assert!(result.is_ok());
        let (cycles, _, _) = result.unwrap();
        assert_eq!(cycles.len(), 8);
    }

    #[test]
    fn edge_january_before_ipchun() {
        // Birth in January (before 입춘) -> year pillar from previous year
        // Direction uses previous year's stem
        let pillars = make_pillars(2024, 1, 15, 6, 0);
        // Before 입춘 2024 -> saju year 2023 -> 癸卯 (Yin)
        assert_eq!(pillars.year.stem.yinyang(), YinYang::Yin);

        let solar_date = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();
        let (cycles, direction, _) =
            calculate_major_cycles(&pillars, Gender::Female, solar_date, 6, 0).unwrap();

        // Yin + Female = Forward
        assert_eq!(direction, CycleDirection::Forward);
        assert_eq!(cycles.len(), 8);
    }

    #[test]
    fn edge_december_late_year() {
        // Birth in December (after 대설)
        let pillars = make_pillars(2000, 12, 20, 10, 0);
        let solar_date = NaiveDate::from_ymd_opt(2000, 12, 20).unwrap();
        let result = calculate_major_cycles(&pillars, Gender::Male, solar_date, 10, 0);
        assert!(result.is_ok());
        let (cycles, _, start_age) = result.unwrap();
        assert_eq!(cycles.len(), 8);
        assert!(start_age >= 1, "start_age={}", start_age);
    }

    #[test]
    fn edge_early_year_boundary() {
        // 1960-01-05 06:00 (before 입춘 -> saju year 1959 = 己亥 = Yin)
        let pillars = make_pillars(1960, 1, 5, 6, 0);
        assert_eq!(format!("{}", pillars.year), "己亥");
        assert_eq!(pillars.year.stem.yinyang(), YinYang::Yin);

        let solar_date = NaiveDate::from_ymd_opt(1960, 1, 5).unwrap();
        let (cycles, direction, _) =
            calculate_major_cycles(&pillars, Gender::Male, solar_date, 6, 0).unwrap();

        // Yin + Male = Reverse
        assert_eq!(direction, CycleDirection::Reverse);
        assert_eq!(cycles.len(), 8);
    }

    #[test]
    fn all_cycles_have_valid_ganzhi() {
        // Verify all generated GanZhi in major cycles are valid
        let test_cases = [
            (1984, 2, 10, 8, 30, Gender::Male),
            (1990, 7, 20, 15, 0, Gender::Female),
            (2000, 6, 15, 14, 0, Gender::Male),
            (2024, 1, 1, 12, 0, Gender::Female),
            (1960, 1, 5, 6, 0, Gender::Male),
        ];

        for (year, month, day, hour, min, gender) in test_cases {
            let pillars = make_pillars(year, month, day, hour, min);
            let solar_date = NaiveDate::from_ymd_opt(year, month, day).unwrap();
            let (cycles, _, _) =
                calculate_major_cycles(&pillars, gender, solar_date, hour, min).unwrap();

            for cycle in &cycles {
                assert!(
                    cycle.ganzhi.is_valid(),
                    "Invalid GanZhi in 대운 for {}-{}-{}: {}",
                    year,
                    month,
                    day,
                    cycle.ganzhi
                );
            }
        }
    }
}
