# Phase 3: 만세력 Core Engine - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.

**Date:** 2026-03-26
**Phase:** 03-core-engine
**Areas discussed:** 음양력 변환 전략, 야자시/절기 처리, 테스트/검증 전략

---

## 음양력 변환 전략

| Option | Description | Selected |
|--------|-------------|----------|
| 1900-2100 | 대부분 사용자 커버 — manseryeok-js 참조 범위 | |
| 1800-2200 | 더 넓은 범위 | |
| 직접 설명 | 사용자 지정 범위 | ✓ |

**User's choice:** 1940~2100 양력 기준, 해당 범위 음력 포함

---

| Option | Description | Selected |
|--------|-------------|----------|
| 룩업 테이블 | 정적 데이터 내장 — 빠르고 결정적 | |
| 알고리즘 계산 | 천문학 공식 실시간 계산 | |
| Claude 알아서 해 | 최적 방식 판단에 맡김 | ✓ |

**User's choice:** Claude 판단에 맡김

---

| Option | Description | Selected |
|--------|-------------|----------|
| manseryeok-js 주력 | JavaScript 만세력 — 가장 완성도 높음 | ✓ |
| korean_lunar_calendar_py | Python 음력 변환 — 단순 | |
| 둘 다 참조 | 교차 검증 | |

**User's choice:** manseryeok-js 주력

---

## 야자시/절기 처리

| Option | Description | Selected |
|--------|-------------|----------|
| 조자시 관례 | 23:00부터 다음날 일주 적용 — 현대 역학 주류 | ✓ |
| 야자시 관례 | 23:00-01:00을 당일 자시로 처리 | |
| 둘 다 지원 | 사용자 선택 가능 | |

**User's choice:** 조자시 관례 (Recommended)

---

| Option | Description | Selected |
|--------|-------------|----------|
| 내장 테이블 | 절기 날짜/시간 룩업 테이블 — manseryeok-js에서 추출 | ✓ |
| 천문학 계산 | 태양 황경 공식으로 실시간 계산 | |

**User's choice:** 내장 테이블 (Recommended)

---

## 테스트/검증 전략

| Option | Description | Selected |
|--------|-------------|----------|
| 1000+ | 리서치 권장 | |
| 500개 | 기본 커버리지 | |
| 3000+ | 사용자 지정 | ✓ |

**User's choice:** 3000+ (사용자 요청)

---

| Option | Description | Selected |
|--------|-------------|----------|
| 교차 검증 | manseryeok-js + 온라인 만세력 비교 | ✓ |
| 참조 구현체만 | manseryeok-js와만 비교 | |

**User's choice:** 교차 검증 (Recommended)

---

엣지 케이스 (multi-select): 야자시 경계, 절기 경계일, 윤달, KST/JST 전환 (전부 선택)

## Claude's Discretion

- 음양력 변환 구현 방식
- 절기 데이터 포맷
- 테스트 데이터 생성 방식
- Rust 모듈 내부 구조

## Deferred Ideas

None
