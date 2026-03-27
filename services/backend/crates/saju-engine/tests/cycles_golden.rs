//! Golden tests for fortune cycle calculations.
//!
//! Each test case uses manually verified expected values derived from
//! 만세력 calculation rules:
//!   - Year GanZhi: (year - 4) % 60 with 입춘 boundary
//!   - Direction: Yang + Male = Forward, Yang + Female = Reverse,
//!               Yin + Male = Reverse, Yin + Female = Forward
//!   - 대운 sequence: advances from month pillar in direction of travel
//!   - Start age: days to nearest 절기 boundary / 3
//!
//! Covers all 4 direction combinations across decades from 1945 to 2024.

use chrono::NaiveDate;
use saju_common::types::{BirthDateTime, CalendarType};
use saju_engine::cycles::{
    calculate_cycles,
    types::{CycleDirection, Gender},
};
use saju_engine::pillars::four_pillars::calculate_four_pillars;

/// Helper: build BirthDateTime from components
fn birth(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> BirthDateTime {
    let date = NaiveDate::from_ymd_opt(year, month, day).unwrap();
    let time = chrono::NaiveTime::from_hms_opt(hour, minute, 0).unwrap();
    BirthDateTime {
        date,
        time: Some(time),
        calendar_type: CalendarType::Solar,
    }
}

/// Helper: run full pipeline and verify golden values
fn verify_golden(
    year: i32, month: u32, day: u32, hour: u32, minute: u32,
    gender: Gender,
    expected_year_idx: usize,
    expected_direction: CycleDirection,
    expected_daeun: [usize; 3],
    start_age_min: u8,
    start_age_max: u8,
    label: &str,
) {
    let b = birth(year, month, day, hour, minute);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap();
    let result = calculate_cycles(
        &saju.pillars, gender, b.date, hour as u8, minute as u8, ref_date,
    ).unwrap();

    // Verify year pillar GanZhi index
    assert_eq!(
        saju.pillars.year.index(), expected_year_idx,
        "{}: year pillar index mismatch (got {}, expected {})",
        label, saju.pillars.year.index(), expected_year_idx
    );

    // Verify direction
    assert_eq!(
        result.direction, expected_direction,
        "{}: direction mismatch", label
    );

    // Verify first 3 대운 GanZhi indices
    assert_eq!(
        result.major_cycles[0].ganzhi.index(), expected_daeun[0],
        "{}: 대운[0] mismatch (got {}, expected {})",
        label, result.major_cycles[0].ganzhi.index(), expected_daeun[0]
    );
    assert_eq!(
        result.major_cycles[1].ganzhi.index(), expected_daeun[1],
        "{}: 대운[1] mismatch (got {}, expected {})",
        label, result.major_cycles[1].ganzhi.index(), expected_daeun[1]
    );
    assert_eq!(
        result.major_cycles[2].ganzhi.index(), expected_daeun[2],
        "{}: 대운[2] mismatch (got {}, expected {})",
        label, result.major_cycles[2].ganzhi.index(), expected_daeun[2]
    );

    // Verify start age within tolerance (+-1 year)
    assert!(
        result.major_cycle_start_age >= start_age_min
            && result.major_cycle_start_age <= start_age_max,
        "{}: start_age {} outside expected range [{}, {}]",
        label, result.major_cycle_start_age, start_age_min, start_age_max
    );

    // Verify 8 대운 periods
    assert_eq!(result.major_cycles.len(), 8, "{}: should have 8 대운", label);
}

// =============================================================================
// Case 1: Yang year + Male = Forward (1980s)
// 1984-02-10 08:30 Male
// Year: 甲子(0), 甲=Yang -> Male -> Forward
// Month: 丙寅(2), Forward: 丁卯(3), 戊辰(4), 己巳(5)
// Start age: ~8 (days to 경칩 ~Mar 5 / 3)
// =============================================================================

#[test]
fn golden_01_1984_male_yang_forward() {
    verify_golden(
        1984, 2, 10, 8, 30,
        Gender::Male,
        0,   // 甲子
        CycleDirection::Forward,
        [3, 4, 5],  // 丁卯, 戊辰, 己巳
        7, 9,       // start age ~8 +/-1
        "Case1: 1984 Yang Male Forward",
    );
}

// =============================================================================
// Case 2: Yang year + Female = Reverse (1990s)
// 1990-07-20 15:00 Female
// Year: 庚午(6), 庚=Yang -> Female -> Reverse
// Month: 癸未(19), Reverse: 壬午(18), 辛巳(17), 庚辰(16)
// Start age: ~4 (days backward to 소서 ~Jul 7)
// =============================================================================

#[test]
fn golden_02_1990_female_yang_reverse() {
    verify_golden(
        1990, 7, 20, 15, 0,
        Gender::Female,
        6,   // 庚午
        CycleDirection::Reverse,
        [18, 17, 16],  // 壬午, 辛巳, 庚辰
        3, 5,          // start age ~4 +/-1
        "Case2: 1990 Yang Female Reverse",
    );
}

// =============================================================================
// Case 3: Yin year + Male = Reverse (2000s, before 입춘)
// 2000-01-15 06:00 Male
// Before 입춘 2000 -> saju year 1999 -> 己卯(15)
// 己=Yin -> Male -> Reverse
// Month: 丁丑(13), Reverse: 丙子(12), 乙亥(11), 甲戌(10)
// Start age: ~3
// =============================================================================

#[test]
fn golden_03_2000_male_yin_reverse_before_ipchun() {
    verify_golden(
        2000, 1, 15, 6, 0,
        Gender::Male,
        15,  // 己卯
        CycleDirection::Reverse,
        [12, 11, 10],  // 丙子, 乙亥, 甲戌
        2, 4,          // start age ~3 +/-1
        "Case3: 2000 Yin Male Reverse (before 입춘)",
    );
}

// =============================================================================
// Case 4: Yang year + Female = Reverse (1960s)
// 1960-03-15 12:00 Female
// Year: 庚子(36), 庚=Yang -> Female -> Reverse
// Month: 己卯(15), Reverse: 戊寅(14), 丁丑(13), 丙子(12)
// Start age: ~3
// =============================================================================

#[test]
fn golden_04_1960_female_yang_reverse() {
    verify_golden(
        1960, 3, 15, 12, 0,
        Gender::Female,
        36,  // 庚子
        CycleDirection::Reverse,
        [14, 13, 12],  // 戊寅, 丁丑, 丙子
        2, 4,          // start age ~3 +/-1
        "Case4: 1960 Yang Female Reverse",
    );
}

// =============================================================================
// Case 5: Yin year + Male = Reverse (1940s)
// 1945-08-20 10:00 Male
// Year: 乙酉(21), 乙=Yin -> Male -> Reverse
// Month: 甲申(20), Reverse: 癸未(19), 壬午(18), 辛巳(17)
// Start age: ~4
// =============================================================================

#[test]
fn golden_05_1945_male_yin_reverse() {
    verify_golden(
        1945, 8, 20, 10, 0,
        Gender::Male,
        21,  // 乙酉
        CycleDirection::Reverse,
        [19, 18, 17],  // 癸未, 壬午, 辛巳
        3, 5,          // start age ~4 +/-1
        "Case5: 1945 Yin Male Reverse",
    );
}

// =============================================================================
// Case 6: Yin year + Female = Forward (1970s)
// 1975-11-03 22:00 Female
// Year: 乙卯(51), 乙=Yin -> Female -> Forward
// Month: 丙戌(22), Forward: 丁亥(23), 戊子(24), 己丑(25)
// Start age: ~1 (born close to 절기 boundary)
// =============================================================================

#[test]
fn golden_06_1975_female_yin_forward() {
    verify_golden(
        1975, 11, 3, 22, 0,
        Gender::Female,
        51,  // 乙卯
        CycleDirection::Forward,
        [23, 24, 25],  // 丁亥, 戊子, 己丑
        1, 2,          // start age ~1
        "Case6: 1975 Yin Female Forward",
    );
}

// =============================================================================
// Case 7: Yang year + Male = Forward (2020s)
// 2020-06-15 14:00 Male
// Year: 庚子(36), 庚=Yang -> Male -> Forward
// Month: 壬午(18), Forward: 癸未(19), 甲申(20), 乙酉(21)
// Start age: ~7
// =============================================================================

#[test]
fn golden_07_2020_male_yang_forward() {
    verify_golden(
        2020, 6, 15, 14, 0,
        Gender::Male,
        36,  // 庚子
        CycleDirection::Forward,
        [19, 20, 21],  // 癸未, 甲申, 乙酉
        6, 8,          // start age ~7 +/-1
        "Case7: 2020 Yang Male Forward",
    );
}

// =============================================================================
// Case 8: Yin year + Female = Forward (1985)
// 1985-03-15 10:00 Female
// Year: 乙丑(1), 乙=Yin -> Female -> Forward
// Month: 己卯(15), Forward: 庚辰(16), 辛巳(17), 壬午(18)
// Start age: ~7
// =============================================================================

#[test]
fn golden_08_1985_female_yin_forward() {
    verify_golden(
        1985, 3, 15, 10, 0,
        Gender::Female,
        1,   // 乙丑
        CycleDirection::Forward,
        [16, 17, 18],  // 庚辰, 辛巳, 壬午
        6, 8,          // start age ~7 +/-1
        "Case8: 1985 Yin Female Forward",
    );
}

// =============================================================================
// Case 9: Yin year + Male = Reverse (1960s, before 입춘)
// 1968-01-20 05:00 Male
// Before 입춘 -> saju year 1967 -> 丁未(43)
// 丁=Yin -> Male -> Reverse
// Month: 癸丑(49), Reverse: 壬子(48), 辛亥(47), 庚戌(46)
// Start age: ~4
// =============================================================================

#[test]
fn golden_09_1968_male_yin_reverse_before_ipchun() {
    verify_golden(
        1968, 1, 20, 5, 0,
        Gender::Male,
        43,  // 丁未
        CycleDirection::Reverse,
        [48, 47, 46],  // 壬子, 辛亥, 庚戌
        3, 5,          // start age ~4 +/-1
        "Case9: 1968 Yin Male Reverse (before 입춘)",
    );
}

// =============================================================================
// Case 10: 입춘 boundary day (2024-02-04)
// 2024 입춘 is Feb 4 at 03:03 KST. Birth at 10:00 is AFTER 입춘.
// saju year 2024 -> 甲辰(40), 甲=Yang -> Male -> Forward
// Month: 丙寅(2), Forward: 丁卯(3), 戊辰(4), 己巳(5)
// Start age: ~10
// =============================================================================

#[test]
fn golden_10_2024_ipchun_boundary_after() {
    verify_golden(
        2024, 2, 4, 10, 0,
        Gender::Male,
        40,  // 甲辰 (after 입춘 2024)
        CycleDirection::Forward,
        [3, 4, 5],    // 丁卯, 戊辰, 己巳
        9, 11,         // start age ~10 +/-1
        "Case10: 2024 입춘 boundary (after)",
    );
}

// =============================================================================
// Case 11: Yang year + Female = Reverse (1950s)
// 1950-05-05 08:00 Female
// Year: 庚寅(26), 庚=Yang -> Female -> Reverse
// Month: 庚辰(16), Reverse: 己卯(15), 戊寅(14), 丁丑(13)
// Start age: ~10
// =============================================================================

#[test]
fn golden_11_1950_female_yang_reverse() {
    verify_golden(
        1950, 5, 5, 8, 0,
        Gender::Female,
        26,  // 庚寅
        CycleDirection::Reverse,
        [15, 14, 13],  // 己卯, 戊寅, 丁丑
        9, 11,         // start age ~10 +/-1
        "Case11: 1950 Yang Female Reverse",
    );
}

// =============================================================================
// Case 12: Yang year + Male = Forward (2010s)
// 2010-09-01 16:00 Male
// Year: 庚寅(26), 庚=Yang -> Male -> Forward
// Month: 甲申(20), Forward: 乙酉(21), 丙戌(22), 丁亥(23)
// Start age: ~2
// =============================================================================

#[test]
fn golden_12_2010_male_yang_forward() {
    verify_golden(
        2010, 9, 1, 16, 0,
        Gender::Male,
        26,  // 庚寅
        CycleDirection::Forward,
        [21, 22, 23],  // 乙酉, 丙戌, 丁亥
        1, 3,          // start age ~2 +/-1
        "Case12: 2010 Yang Male Forward",
    );
}

// =============================================================================
// Additional verification: all direction combinations are covered
// =============================================================================

#[test]
fn all_four_direction_combinations_covered() {
    // Yang + Male = Forward: Case 1, 7, 10, 12
    // Yang + Female = Reverse: Case 2, 4, 11
    // Yin + Male = Reverse: Case 3, 5, 9
    // Yin + Female = Forward: Case 6, 8

    // This test just verifies we have coverage by running one of each
    let ref_date = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap();

    // Yang + Male = Forward
    let b1 = birth(1984, 2, 10, 8, 30);
    let s1 = calculate_four_pillars(&b1).unwrap();
    let r1 = calculate_cycles(&s1.pillars, Gender::Male, b1.date, 8, 30, ref_date).unwrap();
    assert_eq!(r1.direction, CycleDirection::Forward);

    // Yang + Female = Reverse
    let b2 = birth(1990, 7, 20, 15, 0);
    let s2 = calculate_four_pillars(&b2).unwrap();
    let r2 = calculate_cycles(&s2.pillars, Gender::Female, b2.date, 15, 0, ref_date).unwrap();
    assert_eq!(r2.direction, CycleDirection::Reverse);

    // Yin + Male = Reverse
    let b3 = birth(1945, 8, 20, 10, 0);
    let s3 = calculate_four_pillars(&b3).unwrap();
    let r3 = calculate_cycles(&s3.pillars, Gender::Male, b3.date, 10, 0, ref_date).unwrap();
    assert_eq!(r3.direction, CycleDirection::Reverse);

    // Yin + Female = Forward
    let b4 = birth(1985, 3, 15, 10, 0);
    let s4 = calculate_four_pillars(&b4).unwrap();
    let r4 = calculate_cycles(&s4.pillars, Gender::Female, b4.date, 10, 0, ref_date).unwrap();
    assert_eq!(r4.direction, CycleDirection::Forward);
}

// =============================================================================
// Decades coverage verification
// =============================================================================

#[test]
fn golden_tests_span_multiple_decades() {
    // Verify we have cases from: 1940s, 1950s, 1960s, 1970s, 1980s, 1990s, 2000s, 2010s, 2020s
    let decade_cases: Vec<(i32, u32, u32, u32, u32, Gender)> = vec![
        (1945, 8, 20, 10, 0, Gender::Male),    // 1940s
        (1950, 5, 5, 8, 0, Gender::Female),     // 1950s
        (1960, 3, 15, 12, 0, Gender::Female),   // 1960s
        (1975, 11, 3, 22, 0, Gender::Female),   // 1970s
        (1984, 2, 10, 8, 30, Gender::Male),     // 1980s
        (1990, 7, 20, 15, 0, Gender::Female),   // 1990s
        (2000, 1, 15, 6, 0, Gender::Male),      // 2000s
        (2010, 9, 1, 16, 0, Gender::Male),      // 2010s
        (2024, 2, 4, 10, 0, Gender::Male),      // 2020s
    ];

    let ref_date = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap();
    for (year, month, day, hour, minute, gender) in decade_cases {
        let b = birth(year, month, day, hour, minute);
        let saju = calculate_four_pillars(&b).unwrap();
        let result = calculate_cycles(
            &saju.pillars, gender, b.date, hour as u8, minute as u8, ref_date,
        );
        assert!(
            result.is_ok(),
            "Failed for {}-{:02}-{:02}: {:?}",
            year, month, day, result.err()
        );
        let r = result.unwrap();
        assert_eq!(r.major_cycles.len(), 8, "Should have 8 대운 for {}", year);
    }
}
