# Phase 5: AI Integration & Basic Saju Reading - Context

**Gathered:** 2026-03-27
**Status:** Ready for planning

<domain>
## Phase Boundary

만세력 엔진의 계산 결과를 Claude AI로 자연어 해석하여 사용자에게 전달한다. 사주팔자 기본 분석(성격/적성/인생흐름), 만세력 조회 화면, 성격/적성 분석을 구현한다. AI는 사전 계산된 데이터만 해석 — 사주 계산을 절대 수행하지 않는다.

</domain>

<decisions>
## Implementation Decisions

### AI 해석 톤/스타일
- **D-01:** 어투는 친근한 존댓말 — "당신의 사주를 보니..." 스타일, 친절하지만 존중
- **D-02:** 기본 분석 결과는 상세 수준 — 7-10 단락, 전체적 설명, 읽을거리 풍부
- **D-03:** 해석 구조는 카테고리별 — 성격 → 적성 → 인생흐름 → 조언 순서
- **D-04:** 부정적 운세는 완곡 표현 — "재정적으로 신중함이 필요합니다" (직접 부정 표현 X)
- **D-05:** 전문 용어는 혼합 사용 — "정재(正財, 안정적 재물)" 형태로 용어 + 괄호 설명 병기
- **D-06:** AI 응답은 SSE 스트리밍 — 글자가 하나씩 나타나는 효과로 몰입감
- **D-07:** 동일 사주 + 분석타입 조합으로 캐싱 — Redis에 저장하여 비용 절감

### 만세력 조회 UI
- **D-08:** 전통 표 형식 — 천간/지지/십성/오행을 4주(년/월/일/시) 표로 시각화
- **D-09:** 오행 색상은 모던 컬러 — 앱 테마에 맞는 현대적 팔레트 (전통 오방색 변형)

### 프롬프트 전략
- **D-10:** 프롬프트 템플릿은 모듈식 — 사주 데이터 주입 + 해석 지침 + 톤 설정 모듈 분리
- **D-11:** 프롬프트 버전 관리는 DB — 프롬프트를 PostgreSQL에 저장, 버전별 관리하여 Phase 10 A/B 테스트와 연계

### Claude's Discretion
- Claude API 호출 구현 상세 (reqwest wrapper, retry, timeout)
- 십신/오행 분석 알고리즘 구현
- 용신 식별 로직
- SSE 스트리밍 구현 상세 (Rust → TS Gateway → Flutter)
- 캐시 키 설계 및 TTL 정책
- 프롬프트 모듈 세부 구조
- 만세력 조회 UI 세부 레이아웃

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### 만세력 엔진 (Phase 3+4 산출물)
- `services/backend/crates/saju-engine/src/calendar/types.rs` — 핵심 타입 (HeavenlyStem, EarthlyBranch, GanZhi, FourPillars, SajuResult)
- `services/backend/crates/saju-engine/src/pillars/four_pillars.rs` — calculate_four_pillars() 통합 함수
- `services/backend/crates/saju-engine/src/cycles/` — 대운/세운/월운/일운 계산
- `services/backend/crates/saju-engine/src/ai/mod.rs` — AI 모듈 scaffold
- `services/backend/crates/saju-engine/src/analysis/mod.rs` — 분석 모듈 scaffold
- `services/backend/crates/saju-engine/src/prompts/mod.rs` — 프롬프트 모듈 scaffold

### 인프라 (Phase 1+2 산출물)
- `services/gateway/src/lib/redis.ts` — Redis 클라이언트 (캐싱용)
- `services/gateway/src/middleware/auth.ts` — 인증 미들웨어
- `services/backend/crates/saju-api/src/main.rs` — API 서버 (AppState, 라우트)
- `apps/mobile/lib/core/network/dio_client.dart` — Dio HTTP 클라이언트

### 프로젝트 컨텍스트
- `.planning/PROJECT.md` — Core Value: AI 사주 해석의 정확도
- `.planning/REQUIREMENTS.md` — SAJU-01, SAJU-05, SAJU-06, SAJU-07
- `.planning/ROADMAP.md` — Phase 5 상세
- `.planning/research/STACK.md` — Claude Messages API (direct HTTP via reqwest)
- `.planning/research/ARCHITECTURE.md` — AI 해석 데이터 흐름

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `saju-engine`: ai/analysis/prompts 모듈 scaffold — 구현 추가
- `FourPillars`, `SajuResult` — 4주 계산 결과 구조체
- `CycleResult` — 대운/세운/월운/일운 결과
- Redis 클라이언트 (Gateway DB 0) — AI 해석 캐싱
- Dio + AuthInterceptor — Flutter HTTP 클라이언트

### Established Patterns
- Rust axum 라우트 패턴 (saju-api/src/routes/)
- Hono 미들웨어 패턴 (Gateway)
- Flutter Riverpod AsyncNotifier 패턴 (auth)
- Flutter go_router 네비게이션

### Integration Points
- Rust saju-engine → saju-api 라우트에서 호출
- TS Gateway → Rust Backend HTTP 호출 (backend-client.ts)
- Flutter → TS Gateway API 호출 (Dio)
- SSE: Rust → TS Gateway → Flutter (스트리밍 파이프라인)

</code_context>

<specifics>
## Specific Ideas

- 청월당 스타일 참고: 캐릭터가 설명하는 듯한 친근한 존댓말
- 부정적 해석은 절대 직접 부정하지 않고 "주의가 필요합니다" "신중함이 도움됩니다" 형태로
- 전문 용어를 사용하되 항상 괄호로 설명 — 사주를 모르는 사용자도 이해 가능
- 프롬프트 DB 저장으로 Phase 10 A/B 테스트 시스템과 자연스럽게 연계

</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope

</deferred>

---

*Phase: 05-ai-integration-basic-saju-reading*
*Context gathered: 2026-03-27*
