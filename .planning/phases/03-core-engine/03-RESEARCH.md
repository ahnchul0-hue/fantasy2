# Phase 3: 만세력 Core Engine - Research

**Researched:** 2026-03-26
**Confidence:** HIGH
**Focus:** "What do I need to know to PLAN this phase well?"

---

## 1. 만세력 도메인 개요

### 1.1 사주팔자(四柱八字) 구조

사주팔자는 출생 시각을 4개의 기둥(柱)으로 표현한 것이다. 각 기둥은 천간(天干) 1자 + 지지(地支) 1자 = 2자로 구성되어 총 8자(八字)가 된다.

```
        년주(年柱)  월주(月柱)  일주(日柱)  시주(時柱)
천간:     甲         丙         庚         壬
지지:     子         寅         午         申
```

**천간(天干) 10개:** 甲(갑) 乙(을) 丙(병) 丁(정) 戊(무) 己(기) 庚(경) 辛(신) 壬(임) 癸(계)
**지지(地支) 12개:** 子(자) 丑(축) 寅(인) 卯(묘) 辰(진) 巳(사) 午(오) 未(미) 申(신) 酉(유) 戌(술) 亥(해)

천간 10 x 지지 12의 최소공배수 = **60간지(六十甲子)** 순환 주기.

### 1.2 오행(五行) 매핑

각 천간/지지에는 오행(木火土金水)이 배정된다.

| 오행 | 천간 | 지지 |
|------|------|------|
| 木(목) | 甲, 乙 | 寅, 卯 |
| 火(화) | 丙, 丁 | 巳, 午 |
| 土(토) | 戊, 己 | 辰, 未, 戌, 丑 |
| 金(금) | 庚, 辛 | 申, 酉 |
| 水(수) | 壬, 癸 | 子, 亥 |

추가로 **음양** 구분이 있다:
- 양(陽): 甲, 丙, 戊, 庚, 壬 / 子, 寅, 辰, 午, 申, 戌
- 음(陰): 乙, 丁, 己, 辛, 癸 / 丑, 卯, 巳, 未, 酉, 亥

### 1.3 60간지 순환표

60간지는 (천간 인덱스, 지지 인덱스) 쌍이 동시에 진행하며 순환한다:

```
 0: 甲子   1: 乙丑   2: 丙寅   3: 丁卯   4: 戊辰   5: 己巳
 6: 庚午   7: 辛未   8: 壬申   9: 癸酉  10: 甲戌  11: 乙亥
12: 丙子  13: 丁丑  14: 戊寅  15: 己卯  16: 庚辰  17: 辛巳
18: 壬午  19: 癸未  20: 甲申  21: 乙酉  22: 丙戌  23: 丁亥
24: 戊子  25: 己丑  26: 庚寅  27: 辛卯  28: 壬辰  29: 癸巳
30: 甲午  31: 乙未  32: 丙申  33: 丁酉  34: 戊戌  35: 己亥
36: 庚子  37: 辛丑  38: 壬寅  39: 癸卯  40: 甲辰  41: 乙巳
42: 丙午  43: 丁未  44: 戊申  45: 己酉  46: 庚戌  47: 辛亥
48: 壬子  49: 癸丑  50: 甲寅  51: 乙卯  52: 丙辰  53: 丁巳
54: 戊午  55: 己未  56: 庚申  57: 辛酉  58: 壬戌  59: 癸亥
```

인덱스 공식: `stem_index = ganzhi_index % 10`, `branch_index = ganzhi_index % 12`

---

## 2. 4주 계산 알고리즘

### 2.1 년주(年柱) 계산

**핵심 규칙:** 사주의 연도 변경은 양력 1월 1일이 아니라 **입춘(立春)** 기준이다.

- 입춘은 대략 양력 2월 3~5일에 발생 (연도마다 정확한 시각이 다름)
- 입춘 **이전** 출생 → 전년도 년주 적용
- 입춘 **이후** 출생 → 해당년도 년주 적용

**60간지 인덱스 공식:**
```
year_ganzhi_index = (year - 4) % 60
```
예: 1984년 → (1984 - 4) % 60 = 1980 % 60 = 0 → 甲子年

단, 입춘 이전이면 (year - 1)을 사용해야 한다.

### 2.2 월주(月柱) 계산

**핵심 규칙:** 월주의 월 경계는 양력 1일이 아니라 **절기(節氣)** 기준이다.

12절기와 해당 월:

| 절기 | 대략 양력 | 사주월 | 고정 지지 |
|------|-----------|--------|-----------|
| 입춘(立春) | 2/4 | 1월(寅月) | 寅 |
| 경칩(驚蟄) | 3/6 | 2월(卯月) | 卯 |
| 청명(清明) | 4/5 | 3월(辰月) | 辰 |
| 입하(立夏) | 5/6 | 4월(巳月) | 巳 |
| 망종(芒種) | 6/6 | 5월(午月) | 午 |
| 소서(小暑) | 7/7 | 6월(未月) | 未 |
| 입추(立秋) | 8/8 | 7월(申月) | 申 |
| 백로(白露) | 9/8 | 8월(酉月) | 酉 |
| 한로(寒露) | 10/8 | 9월(戌月) | 戌 |
| 입동(立冬) | 11/7 | 10월(亥月) | 亥 |
| 대설(大雪) | 12/7 | 11월(子月) | 子 |
| 소한(小寒) | 1/6 | 12월(丑月) | 丑 |

**월주 지지는 고정**이며, **월주 천간은 년간(年干)에 따라 결정**된다.

**년간-월간 변환표 (年上起月法):**

| 년간 | 1월(寅) 천간 | 기산 |
|------|-------------|------|
| 甲, 己 | 丙寅 | 丙부터 시작 |
| 乙, 庚 | 戊寅 | 戊부터 시작 |
| 丙, 辛 | 庚寅 | 庚부터 시작 |
| 丁, 壬 | 壬寅 | 壬부터 시작 |
| 戊, 癸 | 甲寅 | 甲부터 시작 |

1월(寅月)의 천간이 정해지면, 2월(卯月)은 다음 천간, 3월(辰月)은 그 다음... 순서대로 진행한다.

### 2.3 일주(日柱) 계산

**핵심:** 일주는 수학적 공식 또는 **룩업 테이블**로 결정한다.

일주는 60간지가 매일 순환하므로 기준일로부터의 일수 차이로 계산 가능하다:

```
기준: 양력 1900년 1월 1일 = 庚子日 (60간지 인덱스: 36)
day_ganzhi_index = (julian_day_number(date) - julian_day_number(1900-01-01) + 36) % 60
```

또는 manseryeok-js처럼 내장 테이블을 사용할 수 있다.

**야자시 처리 (D-05 결정사항: 조자시 관례):**
- 23:00~23:59 출생 → **다음 날**의 일주를 적용
- 이유: 자시(子時)는 23:00에 시작하며, 조자시 관례에서는 23:00부터 새로운 날로 본다

### 2.4 시주(時柱) 계산

**12시진 배정:**

| 시진 | 시간 범위 | 지지 |
|------|-----------|------|
| 자시 | 23:00~00:59 | 子 |
| 축시 | 01:00~02:59 | 丑 |
| 인시 | 03:00~04:59 | 寅 |
| 묘시 | 05:00~06:59 | 卯 |
| 진시 | 07:00~08:59 | 辰 |
| 사시 | 09:00~10:59 | 巳 |
| 오시 | 11:00~12:59 | 午 |
| 미시 | 13:00~14:59 | 未 |
| 신시 | 15:00~16:59 | 申 |
| 유시 | 17:00~18:59 | 酉 |
| 술시 | 19:00~20:59 | 戌 |
| 해시 | 21:00~22:59 | 亥 |

**시주 천간은 일간(日干)에 따라 결정된다 (日上起時法):**

| 일간 | 자시(子) 천간 | 기산 |
|------|-------------|------|
| 甲, 己 | 甲子 | 甲부터 시작 |
| 乙, 庚 | 丙子 | 丙부터 시작 |
| 丙, 辛 | 戊子 | 戊부터 시작 |
| 丁, 壬 | 庚子 | 庚부터 시작 |
| 戊, 癸 | 壬子 | 壬부터 시작 |

자시의 천간이 정해지면, 축시는 다음 천간, 인시는 그 다음... 순서대로 12시진까지 진행한다.

---

## 3. 음양력 변환

### 3.1 왜 룩업 테이블이 필수인가

음력(태음태양력)은 **규칙적인 수학 공식으로 정확하게 계산할 수 없다**. 이유:

1. 음력 한 달의 길이는 29일 또는 30일 (삭망월 평균 29.53일)
2. 윤달(閏月) 삽입 규칙이 천문 관측에 기반하여 비정기적
3. 한국 음력은 중국 음력과 미세하게 다를 수 있음 (특히 윤달 배치)
4. 역사적으로 관측 기반 보정이 적용됨

따라서 **검증된 룩업 테이블을 내장**하는 것이 유일하게 신뢰할 수 있는 방법이다.

### 3.2 manseryeok-js 데이터 구조 분석

manseryeok-js는 음력 데이터를 **비트 패킹된 정수 배열**로 저장한다:

```javascript
// 각 연도의 음력 정보를 하나의 정수로 인코딩
// 비트 레이아웃 (일반적 패턴):
//   - 상위 비트: 윤달 위치 (0이면 윤달 없음, 1~12면 해당 월 뒤에 윤달)
//   - 중간 비트: 각 월의 대소 (30일=대월, 29일=소월) - 12~13비트
//   - 하위 비트: 추가 정보
```

핵심 데이터 테이블:
1. **`LUNAR_DATA[]`** - 연도별 음력 월 대소(大小) + 윤달 정보가 비트 패킹된 배열
2. **`SOLAR_TERMS[]`** - 연도별 24절기 날짜/시각 데이터
3. **`GANZHI_BASE`** - 기준일(epoch)의 60간지 인덱스

### 3.3 korean_lunar_calendar_py 데이터 구조

Python 참조 구현의 데이터 형식:

```python
# 각 연도의 음력 데이터를 16진수로 인코딩
# 예: 0x1694 → 이진수로 변환 후 각 비트가 월의 대소를 나타냄
KOREAN_LUNAR_DATA = [
    0x04bd8,  # 1900년
    0x04ae0,  # 1901년
    # ... 1900~2100까지
]
```

비트 해석:
- bit 0~11: 1~12월 각각의 대소 (1=30일, 0=29일)
- bit 12~15: 윤달 위치 (0=없음)
- 별도 배열 또는 추가 비트: 윤달의 대소

### 3.4 Rust로 포팅 시 데이터 구조 설계

```rust
/// 한 연도의 음력 정보
struct LunarYearInfo {
    /// 각 월의 일수 (29 또는 30). months[0] = 1월, months[11] = 12월
    months: [u8; 12],
    /// 윤달 위치 (0이면 윤달 없음, 1~12이면 해당 월 뒤에 윤달)
    leap_month: u8,
    /// 윤달 일수 (29 또는 30, 윤달 없으면 0)
    leap_month_days: u8,
    /// 해당 음력 연도의 총 일수
    total_days: u16,
}

/// 정적 내장 테이블 (1940~2100)
static LUNAR_TABLE: &[LunarYearInfo] = &[
    // manseryeok-js 데이터를 Rust 구조체로 변환
];
```

권장: 비트 패킹 원본을 Rust `const` 배열로 옮긴 뒤, `const fn` 또는 빌드 타임에 디코딩하여 LunarYearInfo로 변환한다.

### 3.5 양력→음력 변환 알고리즘

```
1. 양력 날짜를 율리우스 일수(Julian Day Number)로 변환
2. 기준일(예: 1940-01-01 음력)부터의 일수 차이 계산
3. LUNAR_TABLE을 순회하며 연도별 총 일수를 누적 차감하여 음력 연도 결정
4. 해당 연도 내에서 월별 일수를 순회하여 음력 월/일 결정
5. 윤달 위치에 도달하면 윤달 일수도 고려
```

### 3.6 음력→양력 변환 알고리즘

```
1. LUNAR_TABLE에서 해당 음력 연도 찾기
2. 음력 1월 1일부터 목표 음력 날짜까지의 일수 누적
   - 윤달 포함 여부에 따라 달라짐 (is_leap_month 플래그 활용)
3. 양력 기준일(해당 음력 연도의 음력 1월 1일에 해당하는 양력 날짜) + 누적 일수
4. 양력 날짜로 변환
```

---

## 4. 절기(節氣) 시스템

### 4.1 24절기 vs 12절기 (월주에 사용하는 것)

24절기 중 **절(節)** 12개만 월 경계에 사용된다:

- 24절기 = 12절(節) + 12기(氣)
- **절(節):** 입춘, 경칩, 청명, 입하, 망종, 소서, 입추, 백로, 한로, 입동, 대설, 소한
- **기(氣):** 우수, 춘분, 곡우, 소만, 하지, 대서, 처서, 추분, 상강, 소설, 동지, 대한

월주 계산에는 **절(節)만** 사용하며, 기(氣)는 무관하다.

### 4.2 절기 데이터 정밀도 요구사항

절기 경계는 **분(分) 단위** 정밀도가 필요하다:

- 같은 날이라도 절기 전환 시각(시:분)에 따라 월주가 달라질 수 있음
- 예: 2024년 입춘이 2월 4일 17:27이면, 2월 4일 17:26 출생은 전월(丑月), 17:27 출생은 당월(寅月)
- manseryeok-js는 절기 정보를 시각 포함하여 저장

### 4.3 절기 데이터 소스

manseryeok-js에서 추출할 절기 데이터 형식:

```
연도별 12절기(節) 날짜+시각 배열 (1940~2100)
[
  { year: 1940, terms: [
    { name: "소한", month: 1, day: 6, hour: 10, minute: 23 },
    { name: "입춘", month: 2, day: 5, hour: 3, minute: 48 },
    // ... 12개
  ]},
  // ...
]
```

Rust에서의 저장:

```rust
/// 한 연도의 12절기(節) 정보
struct SolarTerms {
    /// 12절기 각각의 정확한 시각 (UTC 또는 KST)
    /// terms[0] = 소한, terms[1] = 입춘, ..., terms[11] = 대설
    terms: [(u8, u8, u8, u8); 12],  // (month, day, hour, minute)
}

static SOLAR_TERMS_TABLE: &[SolarTerms] = &[
    // 1940~2100, 161개 항목
];
```

### 4.4 절기 경계 기준 시간대

**중요:** 절기 시각이 KST 기준인지 UTC 기준인지 명확히 해야 한다.

- manseryeok-js의 절기 시각이 어떤 시간대 기준인지 확인 필수
- 대부분의 한국 만세력 데이터는 **KST(UTC+9)** 기준
- 1961년 이전 데이터는 원본 시간대(JST/KST+8:30) 기준일 수 있음 → 확인 필요

---

## 5. 야자시(夜子時) 처리

### 5.1 조자시 vs 야자시 두 관례

사주학에서 23:00~01:00 자시(子時) 처리에 두 가지 관례가 있다:

| 관례 | 23:00~23:59 일주 | 00:00~00:59 일주 | 시주 |
|------|-----------------|-----------------|------|
| **조자시(早子時)** | **다음 날** 일주 적용 | 당일 일주 적용 | 23:00~00:59 모두 子時 |
| **야자시(夜子時)** | **당일** 일주 유지 | 당일 일주 적용 | 23:00~23:59는 야자시(당일 子), 00:00~00:59는 조자시(당일 子) |

### 5.2 프로젝트 결정: 조자시 관례 (D-05)

**결정:** 23:00부터 다음 날 일주를 적용한다.

구현 로직:
```
if birth_hour >= 23 {
    // 일주: 다음 날(date + 1)의 60간지 적용
    // 시주: 자시(子) — 천간은 다음 날 일간 기준으로 계산
    // 년주/월주: 다음 날의 절기/입춘 기준으로 판단
    effective_date = birth_date + 1 day
} else {
    effective_date = birth_date
}
```

**주의:** 23:00 이후 출생 시 날짜 이동은 **일주뿐 아니라 년주/월주에도 영향**을 줄 수 있다. 예:
- 12월 31일 23:30 출생 → 1월 1일로 이동 → 연도 변경 가능 (입춘 확인 필요)
- 절기 경계일 23:30 출생 → 다음 날로 이동 → 월주 변경 가능

---

## 6. KST/JST 시간대 처리

### 6.1 한국 시간대 역사

| 기간 | 시간대 | UTC 오프셋 | 비고 |
|------|--------|-----------|------|
| 1908-04-01 이전 | LMT (지방시) | +8:27:52 | 한성 기준 지방평균시 |
| 1908-04-01 ~ 1912-01-01 | KST | +8:30 | 대한제국 표준시 (동경 127.5도) |
| 1912-01-01 ~ 1954-03-21 | JST | +9:00 | 일제강점기, 일본 표준시 적용 |
| 1954-03-21 ~ 1961-08-10 | KST | +8:30 | 한국 독자 표준시 복원 |
| 1961-08-10 ~ 현재 | KST | +9:00 | 현행 한국 표준시 (동경 135도) |

### 6.2 IANA 시간대 데이터베이스

`chrono-tz`의 `Asia/Seoul`은 위 전환을 모두 반영한다:
- 1954년 3월 21일 00:00 KST → UTC+8:30로 전환
- 1961년 8월 10일 00:00 KST → UTC+9:00로 복원

### 6.3 구현 전략

```rust
use chrono_tz::Asia::Seoul;

fn birth_to_utc(date: NaiveDate, time: NaiveTime) -> DateTime<Utc> {
    // chrono-tz가 역사적 시간대 전환을 자동 처리
    let local_dt = Seoul.from_local_datetime(&NaiveDateTime::new(date, time))
        .single()
        .expect("unambiguous local time");
    local_dt.with_timezone(&Utc)
}
```

**핵심:** 모든 내부 계산은 `NaiveDateTime`(시간대 없는 한국 현지시)으로 수행한다. 시간대 변환은 입력 처리 단계에서만 필요하며, 사주 계산 자체는 현지시 기준이다.

실제로 사주 계산에서 시간대가 영향을 주는 경우:
1. 출생 **장소**가 한국이 아닌 경우 (해외 출생) → v1에서는 한국 출생만 지원해도 충분
2. 역사적 시간대 차이로 인해 동일한 "시계 시각"이 실제로는 다른 태양 위치에 대응 → 전통 사주학에서는 현지 시계 시각을 그대로 사용하는 것이 관례

**결론:** 사주 계산 자체는 사용자가 입력한 현지 시각을 그대로 사용한다. KST/JST 처리는 주로 **절기 데이터의 시간대 기준**과 일관성을 유지하기 위해 필요하다. 절기 데이터가 KST 기준이면, 1954~1961년 출생자의 시각을 KST로 보정해야 정확한 절기 비교가 가능하다.

### 6.4 실질적 영향 범위

KST/JST 차이가 사주에 실질적 영향을 주는 케이스:
- **시주 경계:** +8:30과 +9:00의 차이는 30분. 시주는 2시간 단위이므로, 시주 경계(홀수시 정각) 근처 출생이 아니면 영향 없음
- **일주 경계:** 23:00 야자시 부근에서 30분 차이가 날짜를 바꿀 수 있음
- **절기 경계:** 절기 전환 시각 전후로 30분 차이가 월주를 바꿀 수 있음

---

## 7. manseryeok-js 소스 코드 분석 방향

### 7.1 확인해야 할 핵심 파일/함수

manseryeok-js (github.com/urstory/manseryeok-js)에서 포팅 시 분석해야 할 핵심:

1. **음력 데이터 테이블** - 연도별 월 대소 + 윤달 정보 배열
2. **절기 데이터 테이블** - 연도별 24절기 날짜/시각
3. **양력→음력 변환 함수** - 룩업 테이블 기반 변환 로직
4. **60간지 계산 함수** - 년/월/일/시 각 기둥 계산
5. **년간-월간 매핑 (年上起月法)** - 년간으로부터 월간 도출
6. **일간-시간 매핑 (日上起時法)** - 일간으로부터 시간 도출

### 7.2 데이터 추출 전략

manseryeok-js를 Node.js에서 실행하여 테스트 데이터를 자동 생성:

```javascript
// test-data-generator.js
const Manseryeok = require('manseryeok-js');

const testCases = [];
for (let year = 1940; year <= 2100; year++) {
    // 각 연도의 입춘 전후, 절기 경계, 특수일
    const dates = generateTestDates(year);
    for (const date of dates) {
        for (const hour of [0, 1, 11, 12, 13, 22, 23]) {
            const result = Manseryeok.calculate(year, month, day, hour, 0);
            testCases.push({
                input: { year, month, day, hour, minute: 0, calendar: 'solar' },
                expected: {
                    yearPillar: { stem: result.yearStem, branch: result.yearBranch },
                    monthPillar: { stem: result.monthStem, branch: result.monthBranch },
                    dayPillar: { stem: result.dayStem, branch: result.dayBranch },
                    hourPillar: { stem: result.hourStem, branch: result.hourBranch },
                    lunar: { year: result.lunarYear, month: result.lunarMonth, day: result.lunarDay, isLeap: result.isLeapMonth }
                }
            });
        }
    }
}

fs.writeFileSync('test-data.json', JSON.stringify(testCases, null, 2));
```

### 7.3 교차 검증 소스

manseryeok-js 결과를 다음과 교차 검증:
1. **korean_lunar_calendar_py** - 음력/양력 변환 결과 비교
2. **온라인 만세력 사이트** (예: 사주대박, 만세력닷컴) - 샘플 케이스 수동 검증
3. **천문 데이터** - 한국천문연구원 음력 데이터와 절기 시각 비교

---

## 8. Rust 모듈 설계 방향

### 8.1 기존 scaffold 구조

```
saju-engine/src/
├── lib.rs           # pub mod calendar, pillars, analysis, prompts, ai
├── calendar/
│   └── mod.rs       # 만세력 변환 모듈 (빈 scaffold)
├── pillars/
│   └── mod.rs       # 사주팔자 계산 모듈 (빈 scaffold)
├── analysis/
│   └── mod.rs       # 오행/십신/신살 분석 (Phase 5 범위)
├── prompts/
│   └── mod.rs       # Claude 프롬프트 (Phase 5 범위)
└── ai/
    └── mod.rs       # Claude API 클라이언트 (Phase 5 범위)
```

### 8.2 Phase 3에서 추가할 모듈 구조 (권장)

```
saju-engine/src/
├── calendar/
│   ├── mod.rs              # pub use, 모듈 re-export
│   ├── types.rs            # GanZhi, Stem, Branch, Element, YinYang 등 핵심 타입
│   ├── lunar_data.rs       # 음력 룩업 테이블 (static 상수)
│   ├── solar_terms.rs      # 절기 룩업 테이블 (static 상수)
│   ├── lunar_solar.rs      # 양력↔음력 변환 함수
│   └── timezone.rs         # KST/JST 역사적 시간대 처리
├── pillars/
│   ├── mod.rs              # pub use, 모듈 re-export
│   ├── year_pillar.rs      # 년주 계산 (입춘 기준)
│   ├── month_pillar.rs     # 월주 계산 (절기 기준 + 年上起月法)
│   ├── day_pillar.rs       # 일주 계산 (야자시 포함)
│   ├── hour_pillar.rs      # 시주 계산 (日上起時法)
│   └── four_pillars.rs     # 4주 통합 계산 + 입력→결과 메인 함수
```

### 8.3 핵심 타입 설계

```rust
/// 천간 (10 Heavenly Stems)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HeavenlyStem {
    Gap,   // 甲
    Eul,   // 乙
    Byeong,// 丙
    Jeong, // 丁
    Mu,    // 戊
    Gi,    // 己
    Gyeong,// 庚
    Sin,   // 辛
    Im,    // 壬
    Gye,   // 癸
}

/// 지지 (12 Earthly Branches)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EarthlyBranch {
    Ja,    // 子
    Chuk,  // 丑
    In,    // 寅
    Myo,   // 卯
    Jin,   // 辰
    Sa,    // 巳
    O,     // 午
    Mi,    // 未
    Sin,   // 申
    Yu,    // 酉
    Sul,   // 戌
    Hae,   // 亥
}

/// 오행 (Five Elements)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FiveElement {
    Wood,  // 木
    Fire,  // 火
    Earth, // 土
    Metal, // 金
    Water, // 水
}

/// 음양
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum YinYang {
    Yang,  // 陽
    Yin,   // 陰
}

/// 간지 쌍 (천간 + 지지)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GanZhi {
    pub stem: HeavenlyStem,
    pub branch: EarthlyBranch,
}

/// 사주팔자 계산 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FourPillars {
    pub year: GanZhi,   // 년주
    pub month: GanZhi,  // 월주
    pub day: GanZhi,    // 일주
    pub hour: GanZhi,   // 시주
}

/// 음력 날짜
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LunarDate {
    pub year: i32,
    pub month: u8,      // 1~12
    pub day: u8,        // 1~30
    pub is_leap_month: bool,
}

/// 4주 계산 전체 결과 (Phase 3 output)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SajuResult {
    pub pillars: FourPillars,
    pub lunar_date: LunarDate,
    pub solar_date: chrono::NaiveDate,
    pub birth_time: Option<chrono::NaiveTime>,
    pub timezone_applied: String,  // "KST+9" or "KST+8:30" etc.
}
```

### 8.4 기존 타입과의 통합

`saju-common::types::BirthDateTime`이 이미 존재:
```rust
pub struct BirthDateTime {
    pub date: NaiveDate,
    pub time: Option<NaiveTime>,
    pub calendar_type: CalendarType,  // Solar 또는 Lunar { is_leap_month }
}
```

Phase 3의 메인 함수 시그니처:
```rust
/// 사주팔자 계산 메인 진입점
pub fn calculate_four_pillars(birth: &BirthDateTime) -> Result<SajuResult, SajuError> {
    // 1. 음력/양력 입력 정규화 → 양력 NaiveDate 확보
    // 2. 야자시 처리 → effective_date 결정
    // 3. 시간대 처리 → 절기 비교용 시각 확보
    // 4. 년주 계산 (입춘 기준)
    // 5. 월주 계산 (절기 기준)
    // 6. 일주 계산
    // 7. 시주 계산
    // 8. 음력 날짜 첨부
    // 9. SajuResult 반환
}
```

---

## 9. 테스트 전략

### 9.1 테스트 규모 및 카테고리

D-07 결정: 3000+ 테스트 케이스. 카테고리별 분배:

| 카테고리 | 케이스 수 | 목적 |
|----------|-----------|------|
| 일반 날짜 (무작위 샘플링) | 1500+ | 전체 기간(1940~2100) 커버리지 |
| 절기 경계 (입춘, 경칩 등) | 500+ | 절기 전후 1일 이내, 시각 포함 |
| 야자시 경계 (23:00 전후) | 200+ | 22:59, 23:00, 23:30, 00:00, 00:30 |
| 윤달 | 200+ | 윤달 있는 연도의 윤달 월 전후 |
| KST/JST 전환기 | 100+ | 1954, 1961 전환일 전후 |
| 연도 경계 (입춘 + 양력 1/1) | 200+ | 1월~2월 초 출생 |
| 시주 경계 | 200+ | 각 시진 경계 시각 전후 |
| 음력→양력→음력 왕복 | 100+ | 변환 정합성 |

### 9.2 테스트 데이터 생성

1. **manseryeok-js 자동 생성:** Node.js 스크립트로 manseryeok-js를 실행하여 JSON 테스트 데이터 생성
2. **korean_lunar_calendar_py 교차 검증:** Python 스크립트로 음력/양력 변환 결과 비교
3. **수동 검증:** 주요 엣지 케이스 20~30개를 온라인 만세력 사이트에서 수동 확인
4. **Rust 테스트 파일:** JSON 테스트 데이터를 `include_str!` 또는 `serde_json`으로 로드

### 9.3 테스트 구조

```rust
#[cfg(test)]
mod tests {
    // 단위 테스트: 각 함수별
    mod lunar_solar_tests;        // 음양력 변환
    mod solar_terms_tests;        // 절기 경계
    mod year_pillar_tests;        // 년주
    mod month_pillar_tests;       // 월주
    mod day_pillar_tests;         // 일주 + 야자시
    mod hour_pillar_tests;        // 시주
    mod four_pillars_tests;       // 통합 테스트

    // 대규모 교차 검증
    mod cross_validation;         // 3000+ 케이스 JSON 로드 → 전수 비교
}
```

### 9.4 교차 검증 실패 처리

교차 검증에서 manseryeok-js와 불일치가 발생하면:
1. 불일치 케이스를 별도 목록으로 분리
2. 온라인 만세력 2~3곳에서 수동 확인하여 어느 쪽이 맞는지 판별
3. manseryeok-js가 틀린 경우도 있을 수 있음 (알려진 버그 확인)
4. 최종 정답이 확인되면 해당 케이스를 "golden test"로 고정

---

## 10. 위험 요소 및 경감 방안

### 10.1 데이터 정확도 위험

| 위험 | 영향 | 경감 |
|------|------|------|
| manseryeok-js 자체의 오류 | 잘못된 테스트 기대값 → 잘못된 구현 | 복수 참조원 교차 검증, 수동 샘플 확인 |
| 절기 시각 정밀도 부족 | 절기 경계 출생의 월주 오류 | 분(分) 단위 정밀도 확보, 천문 데이터와 대조 |
| 음력 데이터 범위 부족 | 1940년 이전 또는 2100년 이후 지원 불가 | D-01 결정대로 1940~2100 범위, 범위 밖 입력 시 명확한 에러 반환 |

### 10.2 구현 복잡도 위험

| 위험 | 영향 | 경감 |
|------|------|------|
| 야자시+절기+입춘 복합 엣지 케이스 | 12/31 23:30 같은 케이스에서 연도/월/일 모두 이동 가능 | 명확한 "effective_date" 개념 도입, 복합 엣지 전용 테스트 |
| 비트 패킹 데이터 디코딩 오류 | 음력 데이터 전체 오염 | 디코딩 단계의 단위 테스트, 디코딩 결과 역검증 |
| 60간지 인덱스 off-by-one | 전체 기둥 1간지씩 오차 | 알려진 날짜(예: 2024-01-01)의 간지를 하드코딩 검증 |

### 10.3 Phase 4 의존성 고려

Phase 3의 출력이 Phase 4(대운/세운) 입력이 되므로:
- `FourPillars` 구조체가 대운 계산에 필요한 모든 정보를 포함하도록 설계
- 대운 계산에 필요한 추가 정보: 성별, 년간의 음양 (양남음녀/음남양녀 → 대운 순행/역행 결정)
- Phase 3 완료 시점에 `SajuResult`에 성별 정보를 포함할지, 별도 파라미터로 받을지 결정 필요

### 10.4 성능 고려사항

- 4주 계산은 순수 룩업 + 산술이므로 마이크로초 단위 수행 예상
- 음양력 변환의 순차 탐색이 병목이 될 수 있으나, 160년분 데이터이므로 무시 가능
- 정적 테이블은 `static`으로 바이너리에 내장 → 메모리 할당 없음
- 벤치마크 목표: 단일 사주 계산 < 10 마이크로초

---

## 11. 핵심 의사결정 필요 사항 (Planning 시 결정)

| # | 결정 사항 | 선택지 | 권장 | 이유 |
|---|----------|--------|------|------|
| 1 | 음력 데이터 원본 | manseryeok-js / korean_lunar_calendar_py / 병행 | **manseryeok-js 우선 + korean_lunar_calendar_py 검증** | manseryeok-js가 더 완전한 데이터셋 (절기 포함) |
| 2 | 절기 데이터 시간대 기준 | KST 고정 / UTC 저장 | **KST 고정** | 한국 만세력 관례, 변환 불필요, 원본 데이터 기준과 일치 |
| 3 | 일주 계산 방식 | 공식 계산 / 룩업 테이블 | **공식 계산** (기준일 offset) | 테이블 불필요, 수학적 정확, 검증 용이 |
| 4 | 타입 이름 (한자 vs 로마자) | 한자(甲/乙) / 한글(갑/을) / 로마자(Gap/Eul) | **로마자 enum + 한자 Display** | Rust enum은 ASCII, Display trait로 한자/한글 출력 |
| 5 | 에러 처리 전략 | panic / Result<T, E> | **Result 전면 사용** | 입력 유효성 실패를 우아하게 처리 |
| 6 | 시간 미입력 시 처리 | 시주 생략 / 기본값 | **시주 `None`으로 3주만 반환** | 40~60% 사용자가 정확한 시간 모름 |
| 7 | `SajuResult`에 성별 포함 | 포함 / Phase 4에서 별도 | **Phase 4에서 별도 파라미터** | Phase 3은 성별 불필요 (대운만 성별 영향) |

---

## 12. 구현 순서 권장

Phase 3 내 Plan 순서는 의존성 기반으로:

```
1. 핵심 타입 정의 (types.rs)
   └── Stem, Branch, GanZhi, Element, YinYang, LunarDate 등
       ↓
2. 음력 데이터 테이블 포팅 (lunar_data.rs)
   └── manseryeok-js에서 비트 패킹 데이터 추출 → Rust static 배열
       ↓
3. 양력↔음력 변환 (lunar_solar.rs) + 테스트
   └── 2번 데이터에 의존
       ↓
4. 절기 데이터 테이블 포팅 (solar_terms.rs)
   └── manseryeok-js에서 절기 시각 추출 → Rust static 배열
       ↓
5. 일주 계산 (day_pillar.rs) + 야자시 처리 + 테스트
   └── 가장 단순한 기둥, 다른 기둥의 기초
       ↓
6. 시주 계산 (hour_pillar.rs) + 테스트
   └── 일주에 의존 (日上起時法)
       ↓
7. 년주 계산 (year_pillar.rs) + 입춘 경계 처리 + 테스트
   └── 4번 절기 데이터에 의존
       ↓
8. 월주 계산 (month_pillar.rs) + 절기 경계 처리 + 테스트
   └── 4번 절기 데이터 + 7번 년주에 의존
       ↓
9. KST/JST 시간대 처리 (timezone.rs) + 테스트
   └── chrono-tz 활용
       ↓
10. 4주 통합 함수 (four_pillars.rs) + 통합 테스트
    └── 3~9번 모두 통합
       ↓
11. 대규모 교차 검증 테스트 (3000+ cases)
    └── JSON 테스트 데이터 생성 → 전수 비교
```

---

## 13. 참조 자료

### 참조 구현체
- **manseryeok-js** (github.com/urstory/manseryeok-js) - JavaScript 만세력, 주력 참조
- **korean_lunar_calendar_py** (github.com/usingsky/korean_lunar_calendar_py) - Python 음력 변환, 교차 검증용

### 사주학 핵심 개념
- **年上起月法(연상기월법):** 년간으로부터 월간을 도출하는 규칙
- **日上起時法(일상기시법):** 일간으로부터 시간을 도출하는 규칙
- **60간지(六十甲子):** 천간10 x 지지12 = 60주기 순환
- **12절기(節氣):** 절(節)만 사용하여 월 경계를 결정 (입춘~소한)

### 기존 프로젝트 자산
- `services/backend/crates/saju-engine/src/` - 5개 모듈 scaffold
- `services/backend/crates/saju-common/src/types.rs` - `BirthDateTime`, `CalendarType`
- `chrono` + `chrono-tz` - workspace 의존성으로 등록 완료
- `serde` + `serde_json` - 직렬화 지원 완료

### 프로젝트 결정사항 요약
- **D-01:** 양력 1940~2100년 범위
- **D-02:** manseryeok-js 주력 참조
- **D-05:** 야자시는 조자시 관례 (23:00 = 다음날)
- **D-06:** 절기 데이터는 내장 룩업 테이블
- **D-07:** 테스트 3000+ 케이스
- **D-08:** manseryeok-js + 온라인 만세력 교차 검증
- **D-09:** 필수 엣지: 야자시, 절기 경계, 윤달, KST/JST

---

*Phase: 03-core-engine*
*Research completed: 2026-03-26*
