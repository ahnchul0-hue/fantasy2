# Phase 2: Authentication & User Management - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-03-26
**Phase:** 02-authentication-user-management
**Areas discussed:** 로그인 흐름, 토큰/세션 전략, 생년월일시 입력 UX

---

## 로그인 흐름

| Option | Description | Selected |
|--------|-------------|----------|
| 카카오 우선 | 카카오 가장 크게, 나머지 나란히 | |
| 동등 배치 | 4개 버튼 동일 크기로 나란히 | ✓ |

**User's choice:** 동등 배치

---

| Option | Description | Selected |
|--------|-------------|----------|
| 로그인 직후 | 로그인 성공 후 생년월일시 입력 화면 | ✓ |
| 첫 사용 시 | 첫 사주 분석 요청 시에 수집 | |

**User's choice:** 로그인 직후 (Recommended)

---

| Option | Description | Selected |
|--------|-------------|----------|
| 토스트 + 재시도 | 하단 토스트 메시지 + 로그인 화면 유지 | ✓ |
| 에러 화면 | 별도 에러 화면으로 이동 | |

**User's choice:** 토스트 + 재시도

---

## 토큰/세션 전략

| Option | Description | Selected |
|--------|-------------|----------|
| Access+Refresh | Access(15분) + Refresh(30일) JWT | ✓ |
| Access only | Access만 길게 설정 | |

**User's choice:** Access+Refresh (Recommended)

---

| Option | Description | Selected |
|--------|-------------|----------|
| 모두 허용 | 여러 기기에서 동시 로그인 | |
| 단일 기기 | 새 기기 로그인 시 기존 세션 만료 | |
| 제한적 다중 | 최대 3대까지 허용 | ✓ |

**User's choice:** 제한적 다중 (최대 3대)

---

| Option | Description | Selected |
|--------|-------------|----------|
| Secure Storage | flutter_secure_storage — iOS Keychain, Android Keystore | ✓ |
| SharedPreferences | 일반 로컬 저장소 | |

**User's choice:** Secure Storage (Recommended)

---

## 생년월일시 입력 UX

| Option | Description | Selected |
|--------|-------------|----------|
| 휠 피커 | 년/월/일/시 각각 스크롤 휠 | ✓ |
| 달력 + 시간 선택 | 날짜는 캘린더, 시간은 드롭다운 | |

**User's choice:** 휠 피커 (Recommended)

---

| Option | Description | Selected |
|--------|-------------|----------|
| 토글 스위치 | 양력(기본) ↔ 음력 토글, 윤달 체크박스 | ✓ |
| 라디오 버튼 | 양력/음력 라디오 버튼 | |

**User's choice:** 토글 스위치 (Recommended)

---

| Option | Description | Selected |
|--------|-------------|----------|
| 모름 옵션 제공 | "시간 모름" 버튼, 시주 제외 분석 | ✓ |
| 필수 입력 | 시간 없으면 분석 불가 | |

**User's choice:** 모름 옵션 제공 (Recommended)

---

## Claude's Discretion

- OAuth2 콜백 URL 구성
- JWT 서명 알고리즘
- Refresh Token rotation
- 소셜 SDK 에러 핸들링
- 프로필 수정 UI

## Deferred Ideas

None — discussion stayed within phase scope
