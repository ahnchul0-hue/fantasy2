# Phase 4: 만세력 Advanced Cycles - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.

**Date:** 2026-03-27
**Phase:** 04-advanced-cycles
**Areas discussed:** 대운 계산 방식

---

## 대운 계산 방식

| Option | Description | Selected |
|--------|-------------|----------|
| 전통 규칙 | 양년 남자/음년 여자 = 순행, 역 = 역행 | ✓ |
| 성별 무관 | 모두 순행으로 통일 | |

**User's choice:** 전통 규칙 (Recommended)

---

| Option | Description | Selected |
|--------|-------------|----------|
| 절기 간격 / 3 | 출생일~가장 가까운 절기 일수 ÷ 3 | ✓ |
| 고정 10년 주기 | 단순화 — 10년 단위 고정 | |

**User's choice:** 절기 간격 / 3 (Recommended)

---

| Option | Description | Selected |
|--------|-------------|----------|
| 통합 API | 대운/세운/월운/일운 모두 계산하는 단일 함수 | ✓ |
| 개별 API | 각 운세 주기별 별도 함수 | |

**User's choice:** 통합 API (Recommended)

## Claude's Discretion

- 세운/월운/일운 계산 상세 구현
- 테스트 데이터 생성
- 운세 주기 결과 구조체 설계

## Deferred Ideas

None
