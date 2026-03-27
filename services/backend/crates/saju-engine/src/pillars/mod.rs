//! 사주팔자 (Four Pillars) calculation module
//! - 년주 (Year Pillar)
//! - 월주 (Month Pillar) - based on 절기, not calendar month
//! - 일주 (Day Pillar) - with 야자시 boundary handling
//! - 시주 (Hour Pillar)

pub mod day_pillar;
pub mod four_pillars;
pub mod hour_pillar;
pub mod month_pillar;
pub mod year_pillar;

pub use day_pillar::{calculate_day_pillar, effective_date_for_yajasi};
pub use four_pillars::calculate_four_pillars;
pub use hour_pillar::{calculate_hour_pillar, hour_to_branch};
pub use month_pillar::calculate_month_pillar;
pub use year_pillar::calculate_year_pillar;

// ---------------------------------------------------------------------------
// Integration tests: all four pillars for known dates
// ---------------------------------------------------------------------------

#[cfg(test)]
mod integration_tests {
    use super::*;
    use crate::calendar::solar_terms::determine_saju_month;
    use crate::calendar::types::{EarthlyBranch, FourPillars, HeavenlyStem};
    use chrono::NaiveDate;

    /// Compute all four pillars for a given birth date and time.
    /// This is the core integration function that ties everything together.
    fn compute_four_pillars(
        year: i32,
        month: u32,
        day: u32,
        hour: u8,
        minute: u8,
    ) -> FourPillars {
        let birth_date = NaiveDate::from_ymd_opt(year, month, day).unwrap();

        // Step 1: Apply 야자시 adjustment
        let effective_date = effective_date_for_yajasi(birth_date, hour);

        // Step 2: Determine saju month and saju year from 절기 boundaries
        let (saju_month, _saju_year) = determine_saju_month(
            effective_date.year(),
            effective_date.month() as u8,
            effective_date.day() as u8,
            hour,
            minute,
        )
        .unwrap();

        // Step 3: Calculate year pillar (uses effective date for 입춘 comparison)
        let year_pillar = calculate_year_pillar(effective_date, hour, minute).unwrap();

        // Step 4: Calculate month pillar (uses year stem + saju month)
        let month_pillar = calculate_month_pillar(year_pillar.stem, saju_month);

        // Step 5: Calculate day pillar (uses effective date)
        let day_pillar = calculate_day_pillar(effective_date);

        // Step 6: Calculate hour pillar (uses day stem + birth hour)
        let hour_pillar = calculate_hour_pillar(day_pillar.stem, hour);

        FourPillars {
            year: year_pillar,
            month: month_pillar,
            day: day_pillar,
            hour: Some(hour_pillar),
        }
    }

    use chrono::Datelike;

    // Test 1: 1984-02-05 00:00 (after 입춘, 甲子年)
    // Expected: Year=甲子, Month=丙寅 (1월), Day=verify, Hour=verify
    #[test]
    fn pillars_1984_02_05_midnight() {
        let p = compute_four_pillars(1984, 2, 5, 0, 0);

        // Year: 1984 (after 입춘) -> (1984-4)%60 = 0 -> 甲子
        assert_eq!(p.year.stem, HeavenlyStem::Gap);
        assert_eq!(p.year.branch, EarthlyBranch::Ja);
        assert_eq!(format!("{}", p.year), "甲子");

        // Month: Year stem 甲 + saju month 1 (寅月, after 입춘) -> 丙寅
        assert_eq!(format!("{}", p.month), "丙寅");

        // Day: 1984-02-05. days from 1900-01-01 = 30715
        // (30715 % 60 + 10) % 60 = (55 + 10) % 60 = 65 % 60 = 5
        // index 5 = stem 5%10=5(己), branch 5%12=5(巳) = 己巳
        let expected_day_idx = 5;
        assert_eq!(p.day.index(), expected_day_idx);

        // Hour: hour 0 = 子시. Day stem = 己(5), jasi_stem = (5%5)*2 = 0 = 甲
        // stem = (0+0)%10 = 0 = 甲, branch = 子
        assert_eq!(format!("{}", p.hour.unwrap()), "甲子");
    }

    // Test 2: 2024-01-01 12:00 (before 입춘, still 2023 saju year)
    #[test]
    fn pillars_2024_01_01_noon() {
        let p = compute_four_pillars(2024, 1, 1, 12, 0);

        // Year: 2024-01-01 is before 입춘 -> saju year 2023
        // (2023-4)%60 = 2019%60 = 39 -> 癸卯
        assert_eq!(format!("{}", p.year), "癸卯");

        // Month: determine_saju_month for 2024-01-01 should be month 11 (子月, after 대설)
        // or month 12 (丑月, after 소한 of 2024 if sohan already passed)
        // Year stem is 癸(9), saju month from 절기 determines the month pillar
        // We just verify it's valid
        assert!(p.month.is_valid());

        // Day: index 0 (甲子, cross-validated with manseryeok-js for 2024-01-01)
        assert_eq!(p.day.index(), 0);

        // Hour: 12:00 = 午시 (branch index 6)
        assert_eq!(p.hour.unwrap().branch, EarthlyBranch::O);
    }

    // Test 3: 2024-02-10 08:30 (설날, after 입춘 2024)
    #[test]
    fn pillars_2024_02_10_morning() {
        let p = compute_four_pillars(2024, 2, 10, 8, 30);

        // Year: 2024-02-10 is after 입춘 -> saju year 2024
        // (2024-4)%60 = 40 -> 甲辰
        assert_eq!(format!("{}", p.year), "甲辰");

        // Month: year stem 甲 + month 1 (after 입춘, before 경칩) -> 丙寅
        assert_eq!(format!("{}", p.month), "丙寅");

        // Day: days from 1900-01-01 to 2024-02-10 = 45330
        // (45330 % 60 + 10) % 60 = (30 + 10) % 60 = 40
        // index 40 = 甲辰 (cross-validated with manseryeok-js)
        let date = NaiveDate::from_ymd_opt(2024, 2, 10).unwrap();
        let days = (date - NaiveDate::from_ymd_opt(1900, 1, 1).unwrap()).num_days();
        assert_eq!(days, 45330);
        assert_eq!(p.day.index(), 40);

        // Hour: 8:30 = 辰시 (branch index 4)
        assert_eq!(p.hour.unwrap().branch, EarthlyBranch::Jin);
    }

    // Test 4: 야자시 test - 2024-03-15 23:30
    #[test]
    fn pillars_yajasi_cross_day() {
        let p = compute_four_pillars(2024, 3, 15, 23, 30);

        // 야자시: effective date is 2024-03-16
        let eff_date = NaiveDate::from_ymd_opt(2024, 3, 16).unwrap();
        let expected_day = calculate_day_pillar(eff_date);
        assert_eq!(p.day, expected_day);

        // Hour: 23:00 = 子시
        assert_eq!(p.hour.unwrap().branch, EarthlyBranch::Ja);
    }

    // Test 5: 2000-06-15 14:00 (summer date)
    #[test]
    fn pillars_2000_06_15_afternoon() {
        let p = compute_four_pillars(2000, 6, 15, 14, 0);

        // Year: 2000 after 입춘 -> (2000-4)%60 = 1996%60 = 16 -> 庚辰
        assert_eq!(format!("{}", p.year), "庚辰");

        // Month: saju month around June -> after 망종(芒種, ~Jun 6), month 5 (午月)
        // Year stem 庚(6), month_one_stem = 4 (戊), month 5 stem = (4+4)%10 = 8 = 壬
        // Branch: month 5 = 午(6) -> 壬午
        assert_eq!(format!("{}", p.month), "壬午");

        // Day: verified by cycle
        assert!(p.day.is_valid());

        // Hour: 14:00 = 未시 (branch index 7)
        assert_eq!(p.hour.unwrap().branch, EarthlyBranch::Mi);
    }

    // Test 6: 1960-01-05 06:00 (near start of year, before 입춘)
    #[test]
    fn pillars_1960_01_05_early() {
        let p = compute_four_pillars(1960, 1, 5, 6, 0);

        // Year: 1960-01-05 before 입춘 -> saju year 1959
        // (1959-4)%60 = 1955%60 = 35 -> 己亥
        assert_eq!(format!("{}", p.year), "己亥");

        // Hour: 6:00 = 卯시 (branch index 3)
        assert_eq!(p.hour.unwrap().branch, EarthlyBranch::Myo);
    }

    // Test 7: Verify all four pillars produce valid GanZhi
    #[test]
    fn all_pillars_are_valid_ganzhi() {
        // Test a spread of dates
        let test_cases = [
            (1984, 2, 5, 0, 0),
            (2000, 6, 15, 14, 0),
            (2024, 1, 1, 12, 0),
            (2024, 2, 10, 8, 30),
            (1960, 1, 5, 6, 0),
            (1990, 7, 20, 18, 0),
            (2050, 11, 30, 3, 0),
            (1940, 3, 15, 9, 0),
        ];

        for (year, month, day, hour, minute) in test_cases {
            let p = compute_four_pillars(year, month, day, hour, minute);
            assert!(
                p.year.is_valid(),
                "year pillar invalid for {}-{}-{} {}:{}",
                year,
                month,
                day,
                hour,
                minute
            );
            assert!(
                p.month.is_valid(),
                "month pillar invalid for {}-{}-{} {}:{}",
                year,
                month,
                day,
                hour,
                minute
            );
            assert!(
                p.day.is_valid(),
                "day pillar invalid for {}-{}-{} {}:{}",
                year,
                month,
                day,
                hour,
                minute
            );
            if let Some(h) = p.hour {
                assert!(
                    h.is_valid(),
                    "hour pillar invalid for {}-{}-{} {}:{}",
                    year,
                    month,
                    day,
                    hour,
                    minute
                );
            }
        }
    }

    // Test 8: 야자시 year boundary - 2024-12-31 23:00
    #[test]
    fn pillars_yajasi_year_boundary() {
        let p = compute_four_pillars(2024, 12, 31, 23, 0);

        // 야자시: effective date is 2025-01-01
        // Year: 2025-01-01 is before 입춘 2025 -> saju year 2024
        // (2024-4)%60 = 40 -> 甲辰
        assert_eq!(format!("{}", p.year), "甲辰");

        // Day pillar should be for 2025-01-01
        let eff_date = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
        assert_eq!(p.day, calculate_day_pillar(eff_date));
    }
}
