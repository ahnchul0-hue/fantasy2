# Phase 1: Project Infrastructure & Database - Context

**Gathered:** 2026-03-26
**Status:** Ready for planning

<domain>
## Phase Boundary

모노레포 구조, Rust workspace, TypeScript API Gateway, Flutter 앱 scaffold, PostgreSQL 스키마, Redis 설정, Docker Compose, CI/CD 파이프라인을 구성한다. 사용자 대면 기능은 없음 — 순수 프로젝트 기반.

</domain>

<decisions>
## Implementation Decisions

### 모노레포 구조
- **D-01:** 기능별 분리 구조 — `apps/mobile/`, `services/backend/`, `services/gateway/`
- **D-02:** Rust workspace에 7개 crate 분리 — saju-common, saju-api, saju-engine, saju-user, saju-subscription, saju-ab, saju-image
- **D-03:** TypeScript API Gateway는 Hono 4.x 사용 (경량, TS-first, Web Standards 기반)
- **D-04:** Flutter 상태 관리는 Riverpod 3.0 사용 (컴파일 타임 안전, 보일러플레이트 적음)
- **D-05:** Rust↔Flutter 간 공유 타입은 OpenAPI 스키마로 정의, 각 언어에서 코드 생성
- **D-06:** Git 브랜치 전략은 Git Flow (develop/release/hotfix 브랜치 분리)

### 코드 품질
- **D-07:** 전체 린팅 설정 — Rust(clippy), TS(ESLint+Prettier), Flutter(dart analyze) + pre-commit hook
- **D-08:** 테스트 전략은 단위 + 통합 — Rust(cargo test), TS(Vitest), Flutter(flutter test) + API 통합 테스트

### DB 스키마
- **D-09:** 사주 계산 결과(4주, 십성, 오행 등)는 PostgreSQL JSONB로 저장 — 스키마 변경 용이
- **D-10:** DB 마이그레이션은 sqlx migrate 사용 (Rust 생태계 통합)
- **D-11:** Redis 용도: 세션 캐시, 사용량 카운터, 운세 캐시, Rate Limiting (4가지 전부)

### 배포/인프라
- **D-12:** 클라우드 플랫폼은 Fly.io(백엔드/게이트웨이) + Supabase(PostgreSQL) 조합
- **D-13:** 컨테이너 오케스트레이션은 Kubernetes
- **D-14:** CI/CD는 GitHub Actions
- **D-15:** 모니터링은 Sentry(에러 트래킹) + Grafana(메트릭 대시보드)

### Claude's Discretion
- Docker Compose 로컬 개발 환경 상세 구성
- CI 워크플로우 상세 (lint → test → build 순서, 캐싱 전략)
- PostgreSQL 인덱스 전략 (Phase 진행하며 결정)
- Kubernetes 매니페스트 상세 (로컬 개발은 Docker Compose, 프로덕션은 K8s)
- PgBouncer 커넥션 풀링 설정

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### 프로젝트 컨텍스트
- `.planning/PROJECT.md` — 프로젝트 비전, Core Value, 기술 스택 제약조건
- `.planning/REQUIREMENTS.md` — 전체 v1 요구사항 37개 (Phase 1은 인프라이므로 직접 매핑 없음)
- `.planning/ROADMAP.md` — Phase 1 상세 + 전체 의존성 구조

### 리서치
- `.planning/research/STACK.md` — 기술 스택 추천 (라이브러리 버전 포함)
- `.planning/research/ARCHITECTURE.md` — 시스템 아키텍처 구성, 컴포넌트 경계, 데이터 흐름
- `.planning/research/PITFALLS.md` — 만세력 구현 위험, IAP 규정, 인프라 주의사항

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- 없음 — 그린필드 프로젝트, 기존 코드 없음

### Established Patterns
- 없음 — 이 Phase에서 패턴을 확립함

### Integration Points
- Phase 2(Auth)가 users 테이블과 JWT 인프라에 의존
- Phase 3(만세력)이 saju-engine crate와 saju_profiles 테이블에 의존
- Phase 5(AI)가 모든 인프라 + DB 스키마에 의존

</code_context>

<specifics>
## Specific Ideas

- Fly.io + Supabase 조합으로 빠른 출시에 초점
- Kubernetes는 프로덕션 스케일링용 — 로컬 개발은 Docker Compose
- Git Flow로 release 관리 체계적으로

</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope

</deferred>

---

*Phase: 01-project-infrastructure-database*
*Context gathered: 2026-03-26*
