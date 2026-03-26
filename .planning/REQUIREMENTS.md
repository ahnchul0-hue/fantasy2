# Requirements: AI 사주 앱

**Defined:** 2026-03-26
**Core Value:** AI 사주 해석의 정확도 — 전문가 검수 A/B 테스트로 할루시네이션 최소화

## v1 Requirements

Requirements for initial release. Each maps to roadmap phases.

### 만세력 엔진

- [ ] **MANSE-01**: 양력 생년월일시를 입력하면 천간/지지/오행을 정확하게 계산한다
- [ ] **MANSE-02**: 음력↔양력 변환을 정확하게 처리한다 (윤달 포함)
- [ ] **MANSE-03**: 대운/세운/월운/일운을 정확하게 계산한다
- [ ] **MANSE-04**: 야자시(23:00~01:00) 경계를 올바르게 처리한다
- [ ] **MANSE-05**: 절기 기반 월 경계를 정확하게 계산한다 (양력 월이 아닌 절기 기준)
- [ ] **MANSE-06**: 한국 시간대 변환(KST/JST 역사적 전환)을 올바르게 처리한다

### 인증

- [ ] **AUTH-01**: 사용자가 카카오/네이버/애플 소셜 로그인으로 가입할 수 있다
- [ ] **AUTH-02**: 사용자가 생년월일시(양력/음력)를 프로필에 저장할 수 있다
- [ ] **AUTH-03**: 사용자 세션이 앱 재시작 시에도 유지된다
- [ ] **AUTH-04**: 사용자가 로그아웃할 수 있다

### 사주 분석

- [ ] **SAJU-01**: 사용자가 사주팔자 기본 분석을 받을 수 있다 (성격, 적성, 인생 흐름)
- [ ] **SAJU-02**: 사용자가 두 사람의 궁합을 볼 수 있다 (연애/결혼 궁합)
- [ ] **SAJU-03**: 사용자가 오늘의 운세를 매일 받을 수 있다 (일간 운세)
- [ ] **SAJU-04**: 사용자가 이번달 운세를 월 1회 받을 수 있다 (월간 운세)
- [ ] **SAJU-05**: 사용자가 만세력 조회를 할 수 있다 (천간/지지/십성/지장간 시각화)
- [ ] **SAJU-06**: 사용자가 성격/적성 분석을 받을 수 있다 (사주 기반)
- [ ] **SAJU-07**: AI가 사주 해석 시 만세력 엔진의 계산 결과만 기반으로 자연어 해석한다 (AI가 사주 계산하지 않음)

### 질문형 상담

- [ ] **QNST-01**: 사용자가 자유 질문을 입력하면 사주 기반 AI 답변을 받을 수 있다
- [ ] **QNST-02**: 답변이 사용자의 사주 데이터를 맥락으로 포함한다
- [ ] **QNST-03**: 구독 등급별 월간 질문 횟수가 제한된다

### 수익화

- [ ] **PAY-01**: 사용자가 무료 운세(1~3줄)를 볼 수 있다
- [ ] **PAY-02**: 사용자가 건별 결제(1,000~2,000원)로 상세 분석을 받을 수 있다
- [ ] **PAY-03**: 사용자가 일반 구독(월 15,000원)에 가입할 수 있다
- [ ] **PAY-04**: 사용자가 프리미엄 구독(월 30,000원)에 가입할 수 있다
- [ ] **PAY-05**: 일반 구독자가 오늘운세 5~8줄 매일, 이번달 20~30줄 월1회, 궁합 10~30줄 월3회, 질문 5~8줄 월10회를 이용할 수 있다
- [ ] **PAY-06**: 프리미엄 구독자가 일반 대비 2~3배 사용량을 이용할 수 있다
- [ ] **PAY-07**: iOS App Store 인앱 결제가 정상 작동한다
- [ ] **PAY-08**: Google Play 인앱 결제가 정상 작동한다
- [ ] **PAY-09**: 사용량 제한 시스템이 구독 등급별로 정확하게 작동한다

### 비주얼 & UX

- [ ] **UX-01**: 사주 해설이 웹툰 컷 형식으로 캐릭터와 함께 제공된다
- [ ] **UX-02**: nano banana AI로 웹툰 스타일 이미지가 생성된다
- [ ] **UX-03**: Lottie 애니메이션이 앱 전반(온보딩, 결과 화면, 전환)에 적용된다
- [ ] **UX-04**: 이미지 스타일이 전체 앱에서 일관성을 유지한다

### 품질 보증

- [ ] **QA-01**: 전문가(역학가)가 AI 사주 해석 결과를 검수할 수 있는 관리 시스템이 있다
- [ ] **QA-02**: 동일 사주에 대해 복수의 프롬프트 결과를 A/B 비교할 수 있다
- [ ] **QA-03**: 검수 결과가 프롬프트 최적화에 반영된다
- [ ] **QA-04**: 동일 사용자에게 일관된 해석이 제공된다 (모순 방지)

## v2 Requirements

Deferred to future release. Tracked but not in current roadmap.

### 콘텐츠 확장

- **V2-01**: 신년운세 상세 보고서 (연1회, 마케팅 콘텐츠)
- **V2-02**: 대운/세운 흐름 시각화 (인생 타임라인)
- **V2-03**: 재물운/재테크 운세 특화
- **V2-04**: AI 맞춤형 실행 가이드 (행동 추천)
- **V2-05**: 푸시 알림 (오늘 운세 알림)

### 확장 점술

- **V2-06**: 타로 (사주 외 점술 확장)
- **V2-07**: 꿈해몽

## Out of Scope

Explicitly excluded. Documented to prevent scope creep.

| Feature | Reason |
|---------|--------|
| 웹 서비스 | 앱 전용 — 모바일 UX(Lottie/웹툰)에 집중, 인앱 결제 활용 |
| 실시간 전문가 1:1 상담 | 상담사 수급/품질 관리 비용 막대, 확장성 없음 — AI 질문형 상담으로 대체 |
| SNS 커뮤니티 | 커뮤니티 관리 비용, 개인 사주 정보 프라이버시 문제 |
| AI 부적/탈리스만 생성 | 미신 조장 논란, 브랜드 신뢰도 훼손, 법적 리스크 |
| 무제한 AI 챗봇 | LLM API 비용 통제 불가 — 사용량 제한 적용 |
| 타로/관상 (v1) | 각 점술마다 별도 엔진 필요, 정확도 희석 — v2 이후 검토 |

## Traceability

Which phases cover which requirements. Updated during roadmap creation.

| Requirement | Phase | Status |
|-------------|-------|--------|
| MANSE-01 | Phase 3: 만세력 Core Engine | Pending |
| MANSE-02 | Phase 3: 만세력 Core Engine | Pending |
| MANSE-03 | Phase 4: 만세력 Advanced Cycles | Pending |
| MANSE-04 | Phase 3: 만세력 Core Engine | Pending |
| MANSE-05 | Phase 3: 만세력 Core Engine | Pending |
| MANSE-06 | Phase 3: 만세력 Core Engine | Pending |
<<<<<<< HEAD
| AUTH-01 | Phase 2: Authentication & User Management | In Progress (backend+gateway 02-01,02-02,02-04) |
| AUTH-02 | Phase 2: Authentication & User Management | In Progress (backend 02-01) |
| AUTH-03 | Phase 2: Authentication & User Management | In Progress (backend+gateway 02-04, flutter pending) |
| AUTH-04 | Phase 2: Authentication & User Management | In Progress (backend+gateway 02-04, flutter pending) |
=======
| AUTH-01 | Phase 2: Authentication & User Management | In Progress (backend 02-01, gateway 02-02, flutter 02-03) |
| AUTH-02 | Phase 2: Authentication & User Management | In Progress (backend 02-01, gateway 02-02, flutter 02-03) |
| AUTH-03 | Phase 2: Authentication & User Management | In Progress (flutter 02-03 auto-login) |
| AUTH-04 | Phase 2: Authentication & User Management | In Progress (gateway 02-02, flutter 02-03 logout) |
>>>>>>> worktree-agent-a3d0d984
| SAJU-01 | Phase 5: AI Integration & Basic Saju Reading | Pending |
| SAJU-02 | Phase 8: Content Expansion | Pending |
| SAJU-03 | Phase 8: Content Expansion | Pending |
| SAJU-04 | Phase 8: Content Expansion | Pending |
| SAJU-05 | Phase 5: AI Integration & Basic Saju Reading | Pending |
| SAJU-06 | Phase 5: AI Integration & Basic Saju Reading | Pending |
| SAJU-07 | Phase 5: AI Integration & Basic Saju Reading | Pending |
| QNST-01 | Phase 8: Content Expansion | Pending |
| QNST-02 | Phase 8: Content Expansion | Pending |
| QNST-03 | Phase 8: Content Expansion | Pending |
| PAY-01 | Phase 6: Subscription & Payment Infrastructure | Pending |
| PAY-02 | Phase 6: Subscription & Payment Infrastructure | Pending |
| PAY-03 | Phase 6: Subscription & Payment Infrastructure | Pending |
| PAY-04 | Phase 6: Subscription & Payment Infrastructure | Pending |
| PAY-05 | Phase 7: Usage Quotas & Entitlement Enforcement | Pending |
| PAY-06 | Phase 7: Usage Quotas & Entitlement Enforcement | Pending |
| PAY-07 | Phase 6: Subscription & Payment Infrastructure | Pending |
| PAY-08 | Phase 6: Subscription & Payment Infrastructure | Pending |
| PAY-09 | Phase 7: Usage Quotas & Entitlement Enforcement | Pending |
| UX-01 | Phase 9: Visual Experience | Pending |
| UX-02 | Phase 9: Visual Experience | Pending |
| UX-03 | Phase 9: Visual Experience | Pending |
| UX-04 | Phase 9: Visual Experience | Pending |
| QA-01 | Phase 10: Quality Assurance & A/B Testing | Pending |
| QA-02 | Phase 10: Quality Assurance & A/B Testing | Pending |
| QA-03 | Phase 10: Quality Assurance & A/B Testing | Pending |
| QA-04 | Phase 10: Quality Assurance & A/B Testing | Pending |

**Coverage:**
- v1 requirements: 37 total
- Mapped to phases: 37
- Unmapped: 0

---
*Requirements defined: 2026-03-26*
*Last updated: 2026-03-26 after roadmap creation*
