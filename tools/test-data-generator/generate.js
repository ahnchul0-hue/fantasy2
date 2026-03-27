/**
 * Test data generator for saju-engine cross-validation.
 *
 * Uses @fullstackfamily/manseryeok (by urstory, author of manseryeok-js)
 * to produce 3000+ JSON test cases covering:
 *   1. General dates (1500)
 *   2. Solar term boundaries (500)
 *   3. Yajasi boundaries (200)
 *   4. Leap month dates (200)
 *   5. KST/JST transition dates (100)
 *   6. Year boundary / Ipchun (200)
 *   7. Hour boundary (200)
 *   8. Lunar round-trip (100)
 *
 * NOTE: @fullstackfamily/manseryeok supports 1900-2050. Our engine supports 1940-2100.
 * Cross-validation covers the overlap range: 1940-2050.
 *
 * NOTE: manseryeok does NOT apply 야자시 (hour >= 23 does NOT advance day pillar).
 * Our engine DOES apply 야자시. For hours 23, we must compute expected values
 * by querying manseryeok with the NEXT day's date for day/hour pillars.
 */

import {
  calculateSajuSimple,
  solarToLunar,
  getPillarByHangul,
  getSolarTermsByYear,
  isBeforeLichun,
} from "@fullstackfamily/manseryeok";
import { writeFileSync, mkdirSync } from "fs";
import { dirname, join } from "path";
import { fileURLToPath } from "url";

const __dirname = dirname(fileURLToPath(import.meta.url));

// ------------------------------------------------------------------
// Helpers
// ------------------------------------------------------------------

/** Extract stem/branch indices from a hangul pillar string like "갑자" */
function pillarIndices(hangul) {
  const p = getPillarByHangul(hangul);
  if (!p) return null;
  return { stem: p.tiangan.id, branch: p.dizhi.id };
}

/** Check if a date is valid */
function isValidDate(y, m, d) {
  const dt = new Date(y, m - 1, d);
  return (
    dt.getFullYear() === y && dt.getMonth() === m - 1 && dt.getDate() === d
  );
}

/**
 * Build one test case.
 * For hours >= 23 (야자시), we query manseryeok with the next day to get day/hour pillars
 * that match what our engine (which applies 야자시) would produce.
 */
function buildCase(id, category, year, month, day, hour, minute) {
  if (!isValidDate(year, month, day)) return null;

  // Get saju from manseryeok (no time correction, no 야자시)
  let saju;
  try {
    saju = calculateSajuSimple(year, month, day, hour);
  } catch {
    return null;
  }
  if (!saju) return null;

  // Get lunar date for the original solar date
  let lunar;
  try {
    lunar = solarToLunar(year, month, day);
  } catch {
    return null;
  }
  if (!lunar || !lunar.lunar) return null;

  // For 야자시 (hour >= 23): our engine advances the effective date by 1 day
  // for day pillar calculation. Query manseryeok with the next day for day/hour pillars.
  let dayPillarHangul = saju.dayPillar;
  let hourPillarHangul = saju.hourPillar;

  if (hour >= 23) {
    // Compute next day
    const nextDate = new Date(year, month - 1, day + 1);
    const ny = nextDate.getFullYear();
    const nm = nextDate.getMonth() + 1;
    const nd = nextDate.getDate();

    // Get next day's saju for day pillar
    try {
      const nextSaju = calculateSajuSimple(ny, nm, nd, hour);
      if (nextSaju) {
        dayPillarHangul = nextSaju.dayPillar;
        // Hour pillar depends on day stem, so use next day's hour pillar
        hourPillarHangul = nextSaju.hourPillar;
      }
    } catch {
      // If next day is out of range, skip this case
      return null;
    }
  }

  const yearIdx = pillarIndices(saju.yearPillar);
  const monthIdx = pillarIndices(saju.monthPillar);
  const dayIdx = pillarIndices(dayPillarHangul);
  const hourIdx = pillarIndices(hourPillarHangul);

  if (!yearIdx || !monthIdx || !dayIdx || !hourIdx) return null;

  return {
    id,
    category,
    input: {
      solar_year: year,
      solar_month: month,
      solar_day: day,
      hour,
      minute,
      calendar: "solar",
    },
    expected: {
      year_stem: yearIdx.stem,
      year_branch: yearIdx.branch,
      month_stem: monthIdx.stem,
      month_branch: monthIdx.branch,
      day_stem: dayIdx.stem,
      day_branch: dayIdx.branch,
      hour_stem: hourIdx.stem,
      hour_branch: hourIdx.branch,
      lunar_year: lunar.lunar.year,
      lunar_month: lunar.lunar.month,
      lunar_day: lunar.lunar.day,
      is_leap_month: lunar.lunar.isLeapMonth,
    },
  };
}

/** Seeded pseudo-random number generator (simple LCG) */
function createRng(seed) {
  let state = seed;
  return function () {
    state = (state * 1664525 + 1013904223) & 0xffffffff;
    return (state >>> 0) / 0x100000000;
  };
}

// ------------------------------------------------------------------
// Category generators
// ------------------------------------------------------------------

function generateGeneralDates(cases) {
  console.log("Generating general dates...");
  const rng = createRng(42);
  const hours = [0, 1, 3, 6, 8, 11, 12, 13, 15, 18, 20, 22, 23];
  let count = 0;

  // For each decade from 1940 to 2050, sample ~90 random dates
  for (let decade = 1940; decade <= 2040; decade += 10) {
    const perDecade = 135; // aim for ~1500 total across 11 decades = ~136 each
    for (let i = 0; i < perDecade; i++) {
      const year = decade + Math.floor(rng() * 10);
      if (year > 2050) continue;
      const month = 1 + Math.floor(rng() * 12);
      const day = 1 + Math.floor(rng() * 28); // safe day range
      const hour = hours[Math.floor(rng() * hours.length)];

      const c = buildCase(
        `general-${year}-${String(month).padStart(2, "0")}${String(day).padStart(2, "0")}-${String(hour).padStart(2, "0")}00-${i}`,
        "general",
        year,
        month,
        day,
        hour,
        0
      );
      if (c) {
        cases.push(c);
        count++;
      }
    }
  }
  console.log(`  Generated ${count} general date cases`);
}

function generateSolarTermBoundary(cases) {
  console.log("Generating solar term boundary cases...");
  let count = 0;

  // Use only years that have solar term data in the library (2020-2030)
  const years = [2020, 2021, 2022, 2023, 2024, 2025, 2026, 2027, 2028, 2029, 2030];

  for (const year of years) {
    let terms;
    try {
      terms = getSolarTermsByYear(year);
    } catch {
      continue;
    }
    if (!terms || !Array.isArray(terms)) continue;

    // Each solar term: test the day at hours around the transition
    for (const term of terms) {
      if (!term) continue;
      const ty = term.year;
      const tm = term.month;
      const td = term.day;
      if (!ty || !tm || !td) continue;

      // Test: day before at 23:00, exact day at 00:00, exact day at 12:00, day after at 00:00
      const testPoints = [
        { d: -1, h: 23 },
        { d: 0, h: 0 },
        { d: 0, h: 6 },
        { d: 0, h: 12 },
        { d: 0, h: 18 },
        { d: 1, h: 0 },
      ];

      for (const tp of testPoints) {
        const dt = new Date(ty, tm - 1, td + tp.d);
        const ay = dt.getFullYear();
        const am = dt.getMonth() + 1;
        const ad = dt.getDate();
        if (ay < 1940 || ay > 2050) continue;

        const c = buildCase(
          `solar_term_boundary-${ay}-${String(am).padStart(2, "0")}${String(ad).padStart(2, "0")}-${String(tp.h).padStart(2, "0")}00`,
          "solar_term_boundary",
          ay,
          am,
          ad,
          tp.h,
          0
        );
        if (c) {
          cases.push(c);
          count++;
        }
      }
    }
  }
  console.log(`  Generated ${count} solar term boundary cases`);
}

function generateYajasiBoundary(cases) {
  console.log("Generating 야자시 boundary cases...");
  let count = 0;
  const rng = createRng(123);

  // 200 cases: test hours 22, 23, 0, 1 for various dates
  for (let i = 0; i < 50; i++) {
    const year = 1940 + Math.floor(rng() * 110);
    if (year > 2050) continue;
    const month = 1 + Math.floor(rng() * 12);
    const day = 2 + Math.floor(rng() * 27); // avoid day 1 to safely do day-1

    for (const hour of [22, 23, 0, 1]) {
      const c = buildCase(
        `yajasi-${year}-${String(month).padStart(2, "0")}${String(day).padStart(2, "0")}-${String(hour).padStart(2, "0")}00-${i}`,
        "yajasi_boundary",
        year,
        month,
        day,
        hour,
        0
      );
      if (c) {
        cases.push(c);
        count++;
      }
    }
  }
  console.log(`  Generated ${count} 야자시 boundary cases`);
}

function generateLeapMonth(cases) {
  console.log("Generating 윤달 (leap month) cases...");
  let count = 0;

  // Find years with leap months by checking lunar dates
  for (let year = 1940; year <= 2050; year++) {
    // Check each month for leap month presence
    for (let month = 1; month <= 12; month++) {
      // Check multiple days in this solar month to find leap months
      for (const day of [5, 15, 25]) {
        if (!isValidDate(year, month, day)) continue;
        let lunar;
        try {
          lunar = solarToLunar(year, month, day);
        } catch {
          continue;
        }
        if (!lunar || !lunar.lunar) continue;

        if (lunar.lunar.isLeapMonth) {
          // Found a leap month date. Generate test cases around it.
          const testDays = [1, 5, 10, 15, 20, 25];
          const testHours = [0, 8, 12, 23];
          for (const td of testDays) {
            for (const th of testHours) {
              if (!isValidDate(year, month, td)) continue;
              const c = buildCase(
                `leap_month-${year}-${String(month).padStart(2, "0")}${String(td).padStart(2, "0")}-${String(th).padStart(2, "0")}00`,
                "leap_month",
                year,
                month,
                td,
                th,
                0
              );
              if (c) {
                cases.push(c);
                count++;
              }
            }
          }
          break; // Found leap month in this solar month, move on
        }
      }
    }
  }
  console.log(`  Generated ${count} 윤달 cases`);
}

function generateTimezoneTransition(cases) {
  console.log("Generating KST/JST timezone transition cases...");
  let count = 0;

  // KST/JST transition dates:
  // 1954-03-21: KST+8:30 starts
  // 1961-08-10: KST+9 starts (modern KST)
  const transitionDates = [
    // Before first transition (JST era)
    { y: 1945, m: 8, d: 14 }, // End of WWII
    { y: 1945, m: 8, d: 15 },
    { y: 1945, m: 8, d: 16 },
    // Around 1954 transition
    { y: 1954, m: 3, d: 19 },
    { y: 1954, m: 3, d: 20 },
    { y: 1954, m: 3, d: 21 },
    { y: 1954, m: 3, d: 22 },
    // Period between transitions
    { y: 1955, m: 6, d: 15 },
    { y: 1957, m: 1, d: 10 },
    { y: 1959, m: 9, d: 20 },
    // Around 1961 transition
    { y: 1961, m: 8, d: 8 },
    { y: 1961, m: 8, d: 9 },
    { y: 1961, m: 8, d: 10 },
    { y: 1961, m: 8, d: 11 },
  ];
  const hours = [0, 6, 8, 12, 18, 22, 23];

  for (const { y, m, d } of transitionDates) {
    for (const h of hours) {
      const c = buildCase(
        `timezone-${y}-${String(m).padStart(2, "0")}${String(d).padStart(2, "0")}-${String(h).padStart(2, "0")}00`,
        "timezone_transition",
        y,
        m,
        d,
        h,
        0
      );
      if (c) {
        cases.push(c);
        count++;
      }
    }
  }
  console.log(`  Generated ${count} timezone transition cases`);
}

function generateYearBoundary(cases) {
  console.log("Generating year boundary / 입춘 cases...");
  let count = 0;

  // Test 입춘 boundary: typically Feb 3-5
  // For selected years, test Jan 1, Feb 3, Feb 4, Feb 5, Feb 6
  const years = [];
  for (let y = 1940; y <= 2050; y += 5) {
    years.push(y);
  }

  for (const year of years) {
    const testDates = [
      { m: 1, d: 1 },
      { m: 1, d: 15 },
      { m: 2, d: 2 },
      { m: 2, d: 3 },
      { m: 2, d: 4 },
      { m: 2, d: 5 },
      { m: 2, d: 6 },
      { m: 12, d: 31 },
    ];
    const hours = [0, 6, 12, 18, 23];

    for (const { m, d } of testDates) {
      for (const h of hours) {
        if (!isValidDate(year, m, d)) continue;
        const c = buildCase(
          `year_boundary-${year}-${String(m).padStart(2, "0")}${String(d).padStart(2, "0")}-${String(h).padStart(2, "0")}00`,
          "year_boundary",
          year,
          m,
          d,
          h,
          0
        );
        if (c) {
          cases.push(c);
          count++;
        }
      }
    }
  }
  console.log(`  Generated ${count} year boundary cases`);
}

function generateHourBoundary(cases) {
  console.log("Generating hour (시주) boundary cases...");
  let count = 0;
  const rng = createRng(456);

  // Test each 시진 boundary hour for selected dates
  // Branch hours: 23-1=자, 1-3=축, 3-5=인, 5-7=묘, 7-9=진, 9-11=사,
  //               11-13=오, 13-15=미, 15-17=신, 17-19=유, 19-21=술, 21-23=해
  const boundaryHours = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23];

  for (let i = 0; i < 10; i++) {
    const year = 1950 + Math.floor(rng() * 100);
    if (year > 2050) continue;
    const month = 1 + Math.floor(rng() * 12);
    const day = 1 + Math.floor(rng() * 28);
    if (!isValidDate(year, month, day)) continue;

    for (const h of boundaryHours) {
      const c = buildCase(
        `hour_boundary-${year}-${String(month).padStart(2, "0")}${String(day).padStart(2, "0")}-${String(h).padStart(2, "0")}00`,
        "hour_boundary",
        year,
        month,
        day,
        h,
        0
      );
      if (c) {
        cases.push(c);
        count++;
      }
    }
  }
  console.log(`  Generated ${count} hour boundary cases`);
}

function generateLunarRoundTrip(cases) {
  console.log("Generating lunar round-trip cases...");
  let count = 0;
  const rng = createRng(789);

  // Solar -> lunar, verify the lunar date from manseryeok
  for (let i = 0; i < 100; i++) {
    const year = 1940 + Math.floor(rng() * 110);
    if (year > 2050) continue;
    const month = 1 + Math.floor(rng() * 12);
    const day = 1 + Math.floor(rng() * 28);
    const hour = Math.floor(rng() * 24);
    if (!isValidDate(year, month, day)) continue;

    const c = buildCase(
      `lunar_roundtrip-${year}-${String(month).padStart(2, "0")}${String(day).padStart(2, "0")}-${String(hour).padStart(2, "0")}00`,
      "lunar_roundtrip",
      year,
      month,
      day,
      hour,
      0
    );
    if (c) {
      cases.push(c);
      count++;
    }
  }
  console.log(`  Generated ${count} lunar round-trip cases`);
}

// ------------------------------------------------------------------
// Main
// ------------------------------------------------------------------

function main() {
  console.log("=== Saju Test Data Generator ===");
  console.log(
    "Source: @fullstackfamily/manseryeok (by urstory, manseryeok-js author)"
  );
  console.log("Range: 1940-2050 (overlap between manseryeok and saju-engine)");
  console.log("");

  const cases = [];

  // Deduplicate by case ID
  const seenIds = new Set();

  function addUnique(newCases) {
    for (const c of newCases) {
      if (!seenIds.has(c.id)) {
        seenIds.add(c.id);
        cases.push(c);
      }
    }
  }

  // Generate each category into temp arrays, then deduplicate
  const general = [];
  generateGeneralDates(general);
  addUnique(general);

  const solarTerm = [];
  generateSolarTermBoundary(solarTerm);
  addUnique(solarTerm);

  const yajasi = [];
  generateYajasiBoundary(yajasi);
  addUnique(yajasi);

  const leapMonth = [];
  generateLeapMonth(leapMonth);
  addUnique(leapMonth);

  const timezone = [];
  generateTimezoneTransition(timezone);
  addUnique(timezone);

  const yearBoundary = [];
  generateYearBoundary(yearBoundary);
  addUnique(yearBoundary);

  const hourBound = [];
  generateHourBoundary(hourBound);
  addUnique(hourBound);

  const lunarRt = [];
  generateLunarRoundTrip(lunarRt);
  addUnique(lunarRt);

  // Count by category
  const categoryCounts = {};
  for (const c of cases) {
    categoryCounts[c.category] = (categoryCounts[c.category] || 0) + 1;
  }

  console.log("\n=== Category summary ===");
  for (const [cat, cnt] of Object.entries(categoryCounts)) {
    console.log(`  ${cat}: ${cnt}`);
  }
  console.log(`  TOTAL: ${cases.length}`);

  const data = {
    metadata: {
      generated_at: new Date().toISOString(),
      source: "@fullstackfamily/manseryeok (manseryeok-js by urstory)",
      source_version: "1.0.7",
      total_cases: cases.length,
      range: "1940-2050",
      notes: [
        "Stem indices: 0=Gap(甲), 1=Eul(乙), ..., 9=Gye(癸)",
        "Branch indices: 0=Ja(子), 1=Chuk(丑), ..., 11=Hae(亥)",
        "For hour >= 23 (야자시): day/hour pillars use effective next day (our engine convention)",
        "manseryeok does NOT apply 야자시; test data is adjusted to match our engine's 야자시 handling",
        "Timezone: manseryeok does NOT apply KST/JST correction in calculateSajuSimple",
      ],
      categories: categoryCounts,
    },
    cases,
  };

  // Write to output directory
  const outputDir = join(__dirname, "output");
  mkdirSync(outputDir, { recursive: true });
  const outputPath = join(outputDir, "test-cases.json");
  writeFileSync(outputPath, JSON.stringify(data, null, 2));
  console.log(`\nWritten to: ${outputPath}`);

  // Also copy to Rust test data directory
  const rustTestDataDir = join(
    __dirname,
    "..",
    "..",
    "services",
    "backend",
    "crates",
    "saju-engine",
    "tests",
    "test_data"
  );
  mkdirSync(rustTestDataDir, { recursive: true });
  const rustPath = join(rustTestDataDir, "cross_validation.json");
  writeFileSync(rustPath, JSON.stringify(data));
  console.log(`Copied to: ${rustPath}`);

  console.log(`\nDone! ${cases.length} test cases generated.`);
}

main();
