# AI 사주 앱 (사주천명)

## What This Is

AI 기반 사주 분석 모바일 앱. 청월당과 같은 사주 서비스를 AI로 구현하여, 사주팔자(기본운세), 궁합, 오늘/이번달 운세, 질문형 상담을 제공한다. iOS와 Android 앱으로만 서비스하며 웹은 제공하지 않는다. Lottie 애니메이션과 웹툰식 이미지를 결합한 시각적으로 몰입감 있는 UX를 제공한다.

## Core Value

사주 해석의 정확도 — AI 할루시네이션을 최소화하고, 역학 전문가 검수 기반 A/B 테스트로 사주 이론에 부합하는 해석을 보장한다.

## Requirements

### Validated

(None yet — ship to validate)

### Active

- [ ] 사주팔자(기본운세) — 생년월일시 기반 사주 분석 (성격, 적성, 인생 흐름)
- [ ] 궁합 — 두 사람의 사주 비교 (연애/결혼 궁합)
- [ ] 오늘의 운세 — 일간 운세 콘텐츠 매일 제공
- [ ] 이번달 운세 — 월간 운세 콘텐츠 월1회 제공
- [ ] 질문형 상담 — 사용자가 궁금한 질문에 사주 기반 답변
- [ ] 4단계 수익 모델 — 무료/건별/일반구독/프리미엄구독
- [ ] 결제 시스템 — 인앱 결제 (iOS App Store, Google Play)
- [ ] 사용량 제한 시스템 — 구독 등급별 이용 횟수/분량 제한
- [ ] A/B 테스트 시스템 — 전문가 검수 기반 사주 해석 정확도 검증
- [ ] Lottie 애니메이션 — 앱 전반에 로티풍 GIF 애니메이션 효과
- [ ] 웹툰식 이미지 — 사주 해설, 온보딩, 전체 UX에 웹툰 컷 형식 이미지
- [ ] 사용자 인증 — 회원가입/로그인/세션 관리

### Out of Scope

- 웹 서비스 — 앱 전용, 웹은 제공하지 않음
- 실시간 채팅 상담 — AI 자동 응답만 제공, 실시간 1:1 상담 없음
- 타로/관상 등 사주 외 점술 — v1은 사주팔자에 집중

## Context

- **참고 서비스**: 청월당 (cheongwoldang.com) — 사주 분석 서비스의 벤치마크
- **AI 정확도 이슈**: 사주 해석에서 AI 할루시네이션 문제 인지. 전문가(역학가) 검수를 통한 A/B 테스트로 프롬프트/모델 최적화 필수
- **이미지 생성**: nano banana (이미지 생성 AI) 활용 예정 — 웹툰/로티 스타일 이미지 제작
- **AI 모델 전략**: 개발 시 Claude Opus 사용, 프로덕션에서는 API 연계 + nano banana(이미지)

## Constraints

- **Tech Stack**: Rust(백엔드) + TypeScript(API 게이트웨이) + Flutter(앱) + PostgreSQL(DB) — 변경 불가
- **Platform**: iOS + Android 앱 전용 (Flutter 크로스 플랫폼)
- **AI Model**: 개발 시 Claude Opus, 프로덕션 API 연계 예정
- **Image**: nano banana 이미지 생성 AI 활용
- **수익 구조**:
  - 무료: 1~3줄 운세
  - 건별: 1,000~2,000원
  - 일반 구독 (월 15,000원): 오늘운세 5~8줄 매일, 이번달 20~30줄 월1회, 궁합 10~30줄 월3회, 질문 5~8줄 월10회
  - 프리미엄 구독 (월 30,000원): 일반 대비 2~3배 사용량

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| 앱 전용 (웹 없음) | 모바일 사용자 집중, 인앱 결제 활용 | — Pending |
| Flutter 크로스 플랫폼 | iOS/Android 동시 개발 효율성 | — Pending |
| Rust 백엔드 | 고성능, 안정성, 메모리 안전성 | — Pending |
| TypeScript API 게이트웨이 | Rust와 Flutter 사이 중간 레이어 | — Pending |
| 전문가 검수 A/B 테스트 | AI 할루시네이션 방지, 사주 해석 신뢰도 확보 | — Pending |
| nano banana 이미지 생성 | 웹툰/로티 스타일 이미지 자동 생성 | — Pending |

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition** (via `/gsd:transition`):
1. Requirements invalidated? → Move to Out of Scope with reason
2. Requirements validated? → Move to Validated with phase reference
3. New requirements emerged? → Add to Active
4. Decisions to log? → Add to Key Decisions
5. "What This Is" still accurate? → Update if drifted

**After each milestone** (via `/gsd:complete-milestone`):
1. Full review of all sections
2. Core Value check — still the right priority?
3. Audit Out of Scope — reasons still valid?
4. Update Context with current state

---
*Last updated: 2026-03-26 after initialization*
