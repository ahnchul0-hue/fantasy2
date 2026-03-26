# Phase 3: 만세력 Core Engine - Context

**Gathered:** 2026-03-26
**Status:** Ready for planning

<domain>
## Phase Boundary

결정적(deterministic) 만세력 엔진을 Rust로 구현한다. 양력 생년월일시를 입력받아 천간/지지/오행을 정확하게 계산하고, 음력↔양력 변환, 야자시/절기 경계, KST/JST 역사적 시간대 전환을 올바르게 처리한다. AI는 이 엔진의 계산 결과만 해석한다 — 사주 계산은 절대 AI에 위임하지 않는다.

</domain>

<decisions>
## Implementation Decisions

### 데이터 범위
- **D-01:** 만세력 데이터 범위는 양력 1940~2100년 — 해당 양력 범위에 대응하는 음력 데이터도 포함
- **D-02:** 참조 구현체는 manseryeok-js를 주력으로 사용하여 Rust로 포팅

### 음양력 변환
- **D-03:** Claude가 최적 방식을 결정 (룩업 테이블 vs 알고리즘)
- **D-04:** 윤달(leap month) 완벽 지원 필수

### 야자시/절기
- **D-05:** 야자시(23:00-01:00) 처리는 조자시 관례 적용 — 23:00부터 다음날 일주 적용 (현대 역학 주류)
- **D-06:** 절기 경계 데이터는 내장 룩업 테이블로 구현 — manseryeok-js에서 추출

### 테스트/검증
- **D-07:** 테스트 케이스 3000+ 규모 — 다양한 엣지 케이스 포함
- **D-08:** 교차 검증 — manseryeok-js + 온라인 만세력 사이트 결과와 비교
- **D-09:** 필수 엣지 케이스: 야자시 경계, 절기 경계일, 윤달, KST/JST 전환 (1961년 전후)

### Claude's Discretion
- 음양력 변환 구현 방식 (룩업 테이블 vs 알고리즘 — 정확도와 성능 기준으로 판단)
- 절기 데이터 포맷 및 저장 구조
- 테스트 데이터 생성 방식 (manseryeok-js 실행 결과 캡처 등)
- Rust 모듈 내부 구조 (calendar, pillars 모듈 세부 구성)

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### 기존 코드
- `services/backend/crates/saju-engine/src/lib.rs` — 5개 모듈 scaffold (calendar, pillars, analysis, prompts, ai)
- `services/backend/crates/saju-engine/src/calendar/` — 만세력 변환 모듈 (빈 scaffold)
- `services/backend/crates/saju-engine/src/pillars/` — 사주팔자 계산 모듈 (빈 scaffold)
- `services/backend/crates/saju-common/src/types.rs` — BirthDateTime 공유 타입

### 리서치
- `.planning/research/STACK.md` — chrono + chrono-tz, 만세력 커스텀 엔진 권장
- `.planning/research/ARCHITECTURE.md` — saju-engine 아키텍처, AI와 계산 분리 원칙
- `.planning/research/PITFALLS.md` — 만세력 구현 위험 (절기, 시간대, 야자시), 신살 미포함 문제

### 참조 구현체
- manseryeok-js (GitHub: urstory/manseryeok-js) — JavaScript 만세력 라이브러리, 주력 참조
- korean_lunar_calendar_py (GitHub: usingsky/korean_lunar_calendar_py) — Python 음력 변환 참조

### 프로젝트 컨텍스트
- `.planning/PROJECT.md` — Core Value: AI 사주 해석의 정확도
- `.planning/REQUIREMENTS.md` — MANSE-01~06 요구사항
- `.planning/ROADMAP.md` — Phase 3 상세 + Phase 4(대운/세운) 의존성

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `saju-engine` crate: calendar/pillars/analysis 모듈 scaffold 존재 — 내부 구현 추가
- `saju-common::types::BirthDateTime` — 생년월일시 타입 (양력/음력, 윤달 포함)
- `chrono` + `chrono-tz` — workspace 의존성으로 이미 등록

### Established Patterns
- Rust workspace 빌드: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`
- 모듈 구조: `pub mod` + `pub use` 패턴 (lib.rs에서 re-export)

### Integration Points
- Phase 4(대운/세운)가 이 엔진의 4주 계산 결과에 직접 의존
- Phase 5(AI 해석)가 이 엔진의 계산 결과를 프롬프트에 주입
- `saju-api`에서 엔진 함수를 직접 호출

</code_context>

<specifics>
## Specific Ideas

- 만세력 엔진은 이 프로젝트의 Core IP — 외부 의존 없이 자체 소유
- 정확도가 Core Value이므로 테스트 3000+개로 철저하게 검증
- manseryeok-js를 주력 참조하되, 결과를 온라인 만세력과도 교차 검증
- 1940~2100 범위면 대부분의 실사용자(현재 생존~미래 출생)를 커버

</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope

</deferred>

---

*Phase: 03-core-engine*
*Context gathered: 2026-03-26*
