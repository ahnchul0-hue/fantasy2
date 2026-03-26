# Phase 1: Project Infrastructure & Database - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-03-26
**Phase:** 01-project-infrastructure-database
**Areas discussed:** 모노레포 구조, DB 스키마 설계, 배포/인프라

---

## 모노레포 구조

| Option | Description | Selected |
|--------|-------------|----------|
| 기능별 분리 | apps/mobile, services/backend, services/gateway — 독립 배포 단위 | ✓ |
| 레이어별 분리 | frontend/, backend/, gateway/ — 플랫 구조 | |

**User's choice:** 기능별 분리 (Recommended)

---

| Option | Description | Selected |
|--------|-------------|----------|
| 7개 crate | saju-common, saju-api, saju-engine, saju-user, saju-subscription, saju-ab, saju-image | ✓ |
| 적게 시작 | saju-core + saju-api 2개로 시작 | |

**User's choice:** 7개 crate (Recommended)

---

| Option | Description | Selected |
|--------|-------------|----------|
| Hono | 경량(7.6KB), TS-first, Web Standards 기반 | ✓ |
| Fastify | 고성능 Node.js, 플러그인 생태계 풍부 | |

**User's choice:** Hono (Recommended)

---

| Option | Description | Selected |
|--------|-------------|----------|
| Riverpod | 컴파일 타임 안전, 보일러플레이트 적음 | ✓ |
| BLoC | 업계 표준, 엄격한 패턴 | |

**User's choice:** Riverpod (Recommended)

---

| Option | Description | Selected |
|--------|-------------|----------|
| Proto/OpenAPI | OpenAPI 스키마로 API 계약 정의, 코드 생성 | ✓ |
| 수동 동기화 | 각각 수동 정의 | |

**User's choice:** Proto/OpenAPI (Recommended)

---

| Option | Description | Selected |
|--------|-------------|----------|
| 전체 설정 | Rust(clippy), TS(ESLint+Prettier), Flutter(dart analyze) + pre-commit hook | ✓ |
| 최소한 | 기본 린터만 | |

**User's choice:** 전체 설정 (Recommended)

---

| Option | Description | Selected |
|--------|-------------|----------|
| 단위 + 통합 | cargo test, Vitest, flutter test + API 통합 | ✓ |
| 단위만 | 단위 테스트만 | |

**User's choice:** 단위 + 통합 (Recommended)

---

| Option | Description | Selected |
|--------|-------------|----------|
| trunk-based | main 직접 배포 | |
| Git Flow | develop/release/hotfix 브랜치 분리 | ✓ |

**User's choice:** Git Flow

---

## DB 스키마 설계

| Option | Description | Selected |
|--------|-------------|----------|
| JSONB | 사주 데이터를 JSONB로 유연하게 저장 | ✓ |
| 정규화 테이블 | 각 필러를 별도 컬럼으로 | |
| 하이브리드 | JSONB + 주요 필드 정규화 | |

**User's choice:** JSONB (Recommended)

---

| Option | Description | Selected |
|--------|-------------|----------|
| sqlx migrate | Rust 생태계 통합 | ✓ |
| diesel migration | Diesel ORM 마이그레이션 | |

**User's choice:** sqlx migrate (Recommended)

---

Redis 용도 (multi-select):
**User's choice:** 세션 캐시, 사용량 카운터, 운세 캐시, Rate Limiting (전부 선택)

---

## 배포/인프라

| Option | Description | Selected |
|--------|-------------|----------|
| AWS | EC2/ECS, RDS, ElastiCache, S3 | |
| GCP | Cloud Run, Cloud SQL, Memorystore | |
| Fly.io + Supabase | 경량 인프라 — 빠른 출시 | ✓ |

**User's choice:** Fly.io + Supabase

---

| Option | Description | Selected |
|--------|-------------|----------|
| Docker Compose | 로컬 개발 + 싱글 서버 | |
| Kubernetes | 대규모 오케스트레이션 | ✓ |

**User's choice:** Kubernetes

---

| Option | Description | Selected |
|--------|-------------|----------|
| GitHub Actions | GitHub 네이티브 CI/CD | ✓ |
| GitLab CI | GitLab 내장 | |

**User's choice:** GitHub Actions (Recommended)

---

| Option | Description | Selected |
|--------|-------------|----------|
| Sentry + Grafana | 에러 트래킹 + 메트릭 대시보드 | ✓ |
| Datadog | 통합 모니터링 — 비용 높음 | |

**User's choice:** Sentry + Grafana (Recommended)

---

## Claude's Discretion

- Docker Compose 로컬 개발 환경 상세 구성
- CI 워크플로우 상세
- PostgreSQL 인덱스 전략
- Kubernetes 매니페스트 상세
- PgBouncer 커넥션 풀링 설정

## Deferred Ideas

None — discussion stayed within phase scope
