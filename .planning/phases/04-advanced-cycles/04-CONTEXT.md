# Phase 4: 만세력 Advanced Cycles - Context

**Gathered:** 2026-03-27
**Status:** Ready for planning

<domain>
## Phase Boundary

대운(10년 주기)/세운(연간)/월운(월간)/일운(일간) 계산을 구현한다. Phase 3의 사주팔자 엔진 위에 운세 주기를 확장하여, 일간/월간 운세(Phase 8)와 인생 흐름 분석(Phase 5)의 기반을 마련한다.

</domain>

<decisions>
## Implementation Decisions

### 대운 계산
- **D-01:** 순행/역행 결정은 전통 규칙 — 양년 남자/음년 여자 = 순행, 음년 남자/양년 여자 = 역행
- **D-02:** 대운 시작 나이 = (출생일~가장 가까운 절기 일수) ÷ 3 — 전통 역학 공식
- **D-03:** 대운은 10년 단위 주기, 월주에서 순행/역행으로 진행

### API 디자인
- **D-04:** 대운/세운/월운/일운 모두 계산하는 통합 함수 제공 — `calculate_cycles()`
- **D-05:** 입력: FourPillars + 성별 + 기준일, 출력: 모든 운세 주기 포함 구조체

### Claude's Discretion
- 세운/월운/일운 계산 상세 구현 (년/월/일의 천간/지지 매핑)
- 테스트 데이터 생성 및 검증 방식
- 운세 주기 결과 구조체 설계
- Phase 3 엔진과의 통합 방식

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### 기존 코드 (Phase 3 산출물)
- `services/backend/crates/saju-engine/src/calendar/types.rs` — HeavenlyStem, EarthlyBranch, GanZhi, FourPillars 타입
- `services/backend/crates/saju-engine/src/calendar/solar_terms.rs` — 절기 데이터 (대운 시작 나이 계산에 필요)
- `services/backend/crates/saju-engine/src/pillars/four_pillars.rs` — calculate_four_pillars() 통합 함수
- `services/backend/crates/saju-engine/src/pillars/mod.rs` — 4주 계산 모듈
- `services/backend/crates/saju-engine/src/lib.rs` — 엔진 진입점

### 프로젝트 컨텍스트
- `.planning/REQUIREMENTS.md` — MANSE-03 요구사항
- `.planning/ROADMAP.md` — Phase 4 상세 + Phase 5/8 의존성
- `.planning/research/PITFALLS.md` — 대운 전환년 엣지 케이스

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `HeavenlyStem`, `EarthlyBranch`, `GanZhi` — 60간지 순환 이미 구현, index 기반 순행/역행 산술 가능
- `determine_saju_month()` — 절기 경계 함수, 대운 시작 나이 계산에 재사용
- `SajuResult` — 4주 결과 구조체, 확장하여 운세 주기 포함 가능
- `SOLAR_TERMS_TABLE` — 1940~2100 절기 데이터, 대운 계산에 직접 사용

### Established Patterns
- Rust 모듈 구조: `pub mod` + `pub use` (calendar/, pillars/ 패턴)
- 테스트: `#[cfg(test)] mod tests` 인라인 + `tests/` 통합 테스트
- 에러 핸들링: `SajuError` enum + `thiserror`

### Integration Points
- Phase 5(AI 해석)가 대운/세운 데이터를 프롬프트에 주입
- Phase 8(일간/월간 운세)가 월운/일운 계산 결과 사용

</code_context>

<specifics>
## Specific Ideas

- 대운은 성별이 필요한 유일한 계산 — Phase 3에서 SajuResult에 성별 미포함, 이 Phase에서 별도 파라미터로 받음
- 통합 API로 한 번 호출에 모든 운세 주기 계산 — Phase 8에서 일운/월운만 필요할 때도 전체 계산 결과를 캐싱 가능

</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope

</deferred>

---

*Phase: 04-advanced-cycles*
*Context gathered: 2026-03-27*
