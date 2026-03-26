# Phase 2: Authentication & User Management - Context

**Gathered:** 2026-03-26
**Status:** Ready for planning

<domain>
## Phase Boundary

사용자가 카카오/네이버/Apple/Google 소셜 로그인으로 가입하고, 생년월일시 프로필을 저장하며, 앱 재시작 시 세션이 유지되고, 로그아웃할 수 있다.

</domain>

<decisions>
## Implementation Decisions

### 로그인 흐름
- **D-01:** 소셜 로그인 버튼 4개(카카오/네이버/Apple/Google) 동등 크기로 나란히 배치
- **D-02:** 신규 가입 시 로그인 성공 직후 생년월일시 입력 화면으로 이동
- **D-03:** 로그인 실패 시 하단 토스트 메시지 표시 + 로그인 화면 유지 (재시도 가능)

### 토큰/세션 전략
- **D-04:** Access Token(15분) + Refresh Token(30일) JWT 조합
- **D-05:** 다중 기기 로그인 최대 3대 허용 — 4번째 기기 로그인 시 가장 오래된 세션 만료
- **D-06:** 토큰은 flutter_secure_storage에 저장 (iOS Keychain / Android Keystore)
- **D-07:** Refresh Token은 Redis 세션 캐시(DB 0)에 저장하여 서버사이드 세션 무효화 가능

### 생년월일시 입력 UX
- **D-08:** 년/월/일/시 각각 스크롤 휠 피커로 입력
- **D-09:** 양력(기본) ↔ 음력 토글 스위치, 음력 선택 시 윤달 체크박스 표시
- **D-10:** "시간 모름" 버튼 제공 — 시간 없이 분석 가능 (시주 제외)

### Claude's Discretion
- OAuth2 콜백 URL 구성 상세
- JWT 서명 알고리즘 선택 (RS256 vs HS256)
- Refresh Token rotation 정책
- 소셜 로그인 SDK 에러 핸들링 상세
- 프로필 수정 UI 레이아웃

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### 인프라 기반
- `.planning/phases/01-project-infrastructure-database/01-CONTEXT.md` — Phase 1 결정사항 (모노레포, DB, Redis 등)
- `.planning/research/STACK.md` — Flutter(kakao_flutter_sdk, sign_in_with_apple, google_sign_in), Rust(jsonwebtoken, argon2), TS(jose) 스택

### DB 스키마
- `services/backend/migrations/20260326000001_create_users.sql` — users 테이블 DDL (provider, birth_date/time 컬럼)

### 기존 코드
- `services/backend/crates/saju-user/src/lib.rs` — UserRepository scaffold (Phase 1에서 생성)
- `services/gateway/src/middleware/logger.ts` — Hono 미들웨어 패턴 참조
- `services/gateway/src/lib/redis.ts` — Redis 클라이언트 (세션 캐시용)

### 프로젝트 컨텍스트
- `.planning/PROJECT.md` — Core Value, 제약조건
- `.planning/REQUIREMENTS.md` — AUTH-01~04 요구사항
- `.planning/research/PITFALLS.md` — 카카오 로그인 우선 전략, IAP 규정 주의사항

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `saju-user` crate: UserRepository 구조체 scaffold 존재 — 확장하여 사용
- `services/gateway/src/middleware/`: logger, error-handler 미들웨어 패턴 — auth 미들웨어도 동일 패턴 적용
- `services/gateway/src/lib/redis.ts`: Redis 클라이언트 — 세션 저장에 활용
- `services/backend/crates/saju-common/src/types.rs`: UserId 타입 정의 — JWT 페이로드에 사용

### Established Patterns
- Hono 라우트 패턴: `services/gateway/src/routes/health.ts` 참조
- Rust axum 핸들러 패턴: `services/backend/crates/saju-api/src/main.rs` 참조
- Flutter Riverpod 상태 관리: `apps/mobile/lib/main.dart` 참조

### Integration Points
- Gateway auth 미들웨어 → 모든 인증 필요 라우트에 적용
- Flutter 로그인 화면 → go_router 네비게이션에 auth guard 추가
- saju-user crate → saju-api에서 호출 (user registration, profile CRUD)

</code_context>

<specifics>
## Specific Ideas

- 한국 시장이므로 카카오가 가장 중요한 로그인 수단이지만, 버튼은 동등하게 배치
- 생년월일시 입력은 사주 앱의 핵심 — 휠 피커로 직관적이고 빠르게
- "시간 모름"이 중요: 많은 사용자가 태어난 시간을 모름 → 시주 제외하고 3주만으로 분석

</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope

</deferred>

---

*Phase: 02-authentication-user-management*
*Context gathered: 2026-03-26*
