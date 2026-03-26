# Phase 2: Authentication & User Management - Research

**Researched:** 2026-03-26
**Phase:** 02-authentication-user-management
**Question:** "What do I need to know to PLAN this phase well?"

---

## 1. Phase Scope & Boundaries

### What This Phase Delivers
소셜 로그인(카카오/네이버/Apple/Google)으로 회원가입, 생년월일시 프로필 저장, JWT 기반 세션 유지, 로그아웃 -- 완전한 인증 파이프라인을 3개 레이어(Flutter, TS Gateway, Rust Backend)에 걸쳐 구현한다.

완료 후:
- 4개 소셜 프로바이더로 로그인/회원가입 가능
- 생년월일시(양력/음력, 윤달, 시간 모름) 프로필 저장/수정
- Access Token(15분) + Refresh Token(30일) JWT 세션 관리
- 앱 재시작 시 자동 로그인 (flutter_secure_storage)
- 최대 3대 기기 동시 로그인, 4번째 시 가장 오래된 세션 만료
- 로그아웃 시 서버사이드 세션 무효화

### What This Phase Does NOT Deliver
- OAuth2 프로바이더별 추가 기능(카카오톡 공유, 네이버 프로필 이미지 동기화 등)
- PII 암호화 at rest (birth_date 컬럼 암호화는 Phase 2에서 설계하되, 구현은 보안 강화 시점으로 판단)
- 비밀번호 기반 로그인 (소셜 로그인 전용)
- 관리자 인증 체계 (Phase 10 QA/AB 관리 시스템에서 별도 구현)
- 이메일 인증 플로우

### Downstream Dependencies (Why This Matters)
| Consumer | What They Need From Phase 2 |
|----------|----------------------------|
| Phase 5 (AI + Saju) | 인증된 사용자 컨텍스트, user_id로 saju_profile 연결, birth_datetime 데이터 |
| Phase 6 (Payment) | 인증된 사용자 + 구독 티어 연동, 사용자별 결제 이력 추적 |
| Phase 7 (Quotas) | Gateway auth 미들웨어가 사용자 티어를 JWT에 포함 → quota 체크 |
| Phase 8 (Content) | 모든 컨텐츠 API가 auth 미들웨어를 통과해야 함 |
| Phase 10 (QA/AB) | user_id 기반 A/B variant 할당 |

---

## 2. OAuth2 Social Login Architecture

### 2.1 전체 인증 흐름 설계

```
Flutter App                    TS Gateway                    Rust Backend
    |                              |                              |
    |-- 1. SDK로 소셜 로그인 ------>|                              |
    |   (카카오/네이버/Apple/Google)|                              |
    |                              |                              |
    |<-- 소셜 access_token --------|                              |
    |                              |                              |
    |-- 2. POST /auth/login ------>|                              |
    |   {provider, social_token}   |                              |
    |                              |-- 3. 소셜 토큰 검증 --------->|
    |                              |   (프로바이더 API 호출)        |
    |                              |                              |
    |                              |<-- 사용자 정보 반환 ----------|
    |                              |                              |
    |                              |-- 4. 사용자 조회/생성 ------->|
    |                              |   POST /internal/users       |
    |                              |                              |
    |                              |<-- user_id, is_new ----------|
    |                              |                              |
    |                              |-- 5. JWT 발급 (자체) ---------|
    |                              |   Access Token + Refresh Token|
    |                              |                              |
    |                              |-- 6. Redis에 세션 저장 -------|
    |                              |   session:{user_id}:{device} |
    |                              |                              |
    |<-- {access_token,           |                              |
    |     refresh_token, is_new}  |                              |
    |                              |                              |
    |-- 7. (신규) 생년월일시 입력 ->|                              |
    |   PUT /users/me/profile      |                              |
    |                              |-- 8. 프로필 업데이트 -------->|
    |                              |                              |
```

**핵심 설계 결정**: Flutter 앱에서 각 소셜 SDK로 직접 로그인하고, 받은 소셜 토큰을 Gateway로 전송한다. Gateway는 소셜 토큰을 검증하고, Rust Backend에 사용자 생성/조회를 위임하며, JWT를 자체 발급한다.

### 2.2 프로바이더별 SDK 통합 상세

#### 카카오 (kakao_flutter_sdk 1.9.x)
- **OAuth2 flow**: `UserApi.instance.loginWithKakaoTalk()` (카카오톡 앱 설치 시) / `loginWithKakaoAccount()` (미설치 시 웹 로그인)
- **필요 정보**: `access_token`, `refresh_token` (카카오 자체 토큰)
- **서버 검증**: Gateway에서 `GET https://kapi.kakao.com/v2/user/me` 호출하여 카카오 user_id, email, nickname 획득
- **설정 필요사항**:
  - Kakao Developers 콘솔에서 앱 등록 → Native App Key + REST API Key
  - iOS: `Info.plist`에 `KAKAO_NATIVE_APP_KEY` + URL Scheme (`kakao{NATIVE_APP_KEY}`) 등록
  - Android: `AndroidManifest.xml`에 `kakao.sdk.AppKey` + redirect Activity 등록
  - 동의항목: 닉네임(필수), 이메일(선택), 프로필 이미지(선택)
- **주의**: 카카오톡 앱이 없는 경우 graceful fallback 필수. `isKakaoTalkInstalled()` 체크 후 분기

#### 네이버 (naver_login_sdk)
- **SDK 선택**: `kakao_flutter_sdk`처럼 공식 Flutter SDK가 없음. `flutter_naver_login` (커뮤니티) 또는 `naver_login_sdk` 사용
- **주의**: pubspec.yaml에 현재 네이버 SDK가 없음 → 의존성 추가 필요
- **OAuth2 flow**: SDK가 네이버 앱/웹 브라우저로 리다이렉트 → access_token 반환
- **서버 검증**: Gateway에서 `GET https://openapi.naver.com/v1/nid/me` (Authorization: Bearer {token})
- **설정 필요사항**:
  - 네이버 개발자센터에서 앱 등록 → Client ID + Client Secret
  - iOS: URL Scheme 등록
  - Android: `AndroidManifest.xml`에 네이버 redirect 설정
  - 동의항목: 이름, 이메일, 별명
- **CONTEXT.md 결정**: REQUIREMENTS.md에는 "카카오/네이버/애플"(AUTH-01)이지만, CONTEXT.md에서는 "카카오/네이버/Apple/Google" 4개 버튼 결정(D-01). Google도 포함

#### Apple (sign_in_with_apple 6.x)
- **OAuth2 flow**: `SignInWithApple.getAppleIDCredential()` → `identityToken` (JWT) + `authorizationCode` 반환
- **서버 검증**: `identityToken`은 Apple이 서명한 JWT → Gateway에서 Apple의 공개키(`https://appleid.apple.com/auth/keys`)로 직접 검증 가능. 별도 API 호출 불필요
- **특수 사항**:
  - Apple은 최초 로그인 시에만 이름/이메일 반환. 이후 로그인에서는 user identifier만 제공 → **반드시 첫 로그인 시 이름/이메일 저장**
  - `nonce` 사용 권장: replay attack 방지
  - App Store 정책상 다른 소셜 로그인이 있으면 Apple Sign-In 필수
- **설정 필요사항**:
  - Apple Developer 콘솔에서 Sign In with Apple capability 활성화
  - iOS: `Runner.entitlements`에 Sign In with Apple 추가
  - Android: Apple Sign In은 네이티브 미지원 → 웹 기반 OAuth2 플로우 사용 (sign_in_with_apple 패키지가 처리)
  - Service ID + Key 설정 (Android/웹용)

#### Google (google_sign_in 6.x)
- **OAuth2 flow**: `GoogleSignIn().signIn()` → `GoogleSignInAuthentication.idToken` (JWT) 반환
- **서버 검증**: `idToken`은 Google이 서명한 JWT → Gateway에서 `https://www.googleapis.com/oauth2/v3/tokeninfo?id_token={token}`으로 검증하거나, Google 공개키로 직접 검증
- **설정 필요사항**:
  - Google Cloud Console에서 OAuth 2.0 클라이언트 ID 생성 (iOS용, Android용 각각)
  - iOS: `GoogleService-Info.plist` + URL Scheme (REVERSED_CLIENT_ID)
  - Android: `google-services.json` (Firebase 설정 시 자동 포함)
  - `firebase_core` 초기화 필요 (이미 pubspec.yaml에 포함)

### 2.3 서버사이드 소셜 토큰 검증 전략

**검증 위치: TS Gateway**
- 이유: 소셜 프로바이더 API 호출은 I/O 바운드 작업. TypeScript에서 처리가 더 빠르고 유연함
- 카카오/네이버: REST API 호출로 사용자 정보 획득 + 토큰 유효성 검증 동시 수행
- Apple/Google: JWT 토큰 자체 검증 (공개키 다운로드 + jose 라이브러리로 서명 검증). API 호출 불필요

**Gateway에서 검증 후 Rust Backend로 전달하는 데이터:**
```typescript
interface VerifiedSocialUser {
  provider: 'kakao' | 'naver' | 'apple' | 'google';
  provider_id: string;        // 소셜 프로바이더의 고유 사용자 ID
  email?: string;             // nullable (Apple은 2회차부터 미제공)
  nickname?: string;          // 카카오/네이버에서 제공
}
```

### 2.4 의존성 추가 필요 목록

**Rust Backend (Cargo.toml workspace):**
- `jsonwebtoken = "9"` -- JWT 생성/검증 (이미 STACK.md에 명시되어 있으나 workspace에 미등록)
- `argon2 = "0.5"` -- 만약 내부 토큰 해싱 필요 시 (현재 소셜 로그인 전용이라 불필요할 수 있음)
- `reqwest = { version = "0.12", features = ["json", "rustls-tls"] }` -- Rust에서 소셜 API 호출 시 (Gateway에서 처리하면 불필요)

**saju-user crate (Cargo.toml):**
- `jsonwebtoken = { workspace = true }` 추가
- `chrono` 추가 (birth_date/time 처리)

**saju-api crate (Cargo.toml):**
- `saju-user = { workspace = true }` 추가 (핸들러에서 UserRepository 사용)
- `sqlx = { workspace = true }` 추가 (DB pool 주입)

**Flutter (pubspec.yaml):**
- 네이버 로그인 SDK 추가 필요: `flutter_naver_login: ^1.8.0` 또는 동등 패키지
- 현재 pubspec.yaml에 네이버 SDK 미포함

**TS Gateway (package.json):**
- 추가 의존성 불필요 (jose, ioredis, zod 모두 설치됨)
- 소셜 토큰 검증은 HTTP 호출(fetch/undici)로 처리 가능

---

## 3. JWT Session Management

### 3.1 토큰 전략 (D-04, D-05, D-07)

| 토큰 | 수명 | 저장 위치 (클라이언트) | 저장 위치 (서버) | 용도 |
|------|------|----------------------|-----------------|------|
| Access Token | 15분 | flutter_secure_storage | 없음 (stateless) | API 요청 인증 |
| Refresh Token | 30일 | flutter_secure_storage | Redis DB 0 | Access Token 재발급 |

### 3.2 JWT 서명 알고리즘 결정 (Claude's Discretion)

**권장: RS256 (RSA + SHA-256)**

| 항목 | RS256 | HS256 |
|------|-------|-------|
| 키 관리 | 비대칭 (공개키/비밀키 쌍) | 대칭 (단일 비밀키) |
| Gateway 검증 | 공개키만으로 검증 가능 | 비밀키 필요 (Gateway에 비밀키 노출) |
| 키 로테이션 | 용이 (JWKS endpoint) | 어려움 (모든 서비스에 새 키 배포) |
| 성능 | 서명 느림, 검증 빠름 | 서명/검증 모두 빠름 |
| 적합성 | 다중 서비스 아키텍처 (Gateway + Backend 분리) | 단일 서비스 |

**이유**: Gateway(TS)와 Backend(Rust)가 분리된 아키텍처에서 RS256이 적합하다. Rust Backend가 비밀키로 JWT를 서명하고, Gateway는 공개키만으로 검증한다. 비밀키가 Gateway에 노출되지 않아 보안상 유리하다.

**구현 방식:**
- Rust Backend (`saju-user` crate): `jsonwebtoken` 크레이트로 RS256 JWT 생성. RSA 키 페어는 환경변수 또는 파일로 주입
- TS Gateway: `jose` 라이브러리로 RS256 JWT 검증. 공개키는 Rust Backend의 JWKS endpoint(`GET /internal/.well-known/jwks.json`)에서 가져오거나 환경변수로 주입

### 3.3 JWT Payload 구조

```json
{
  "sub": "uuid-user-id",
  "provider": "kakao",
  "tier": "free",
  "device_id": "device-fingerprint",
  "iat": 1711411200,
  "exp": 1711412100
}
```

- `sub`: users.id (UUID)
- `provider`: 소셜 프로바이더 (로그 및 디버깅용)
- `tier`: 구독 티어 (Gateway에서 quota 체크 시 사용, Phase 6 이후 활용)
- `device_id`: 기기 식별자 (다중 기기 관리용)
- Refresh Token에는 `device_id` + `jti` (JWT ID, 고유 토큰 식별자) 추가

### 3.4 Refresh Token Rotation (Claude's Discretion)

**권장: Rotation 적용**

Refresh Token 사용 시마다 새로운 Refresh Token을 발급하고, 이전 토큰을 즉시 무효화한다.

**흐름:**
1. 클라이언트가 `POST /auth/refresh` 요청 (expired access_token + valid refresh_token)
2. Gateway가 Redis에서 refresh_token 유효성 확인
3. 새 Access Token + 새 Refresh Token 발급
4. Redis에서 이전 Refresh Token 삭제, 새 Refresh Token 저장
5. 클라이언트에 새 토큰 쌍 반환

**재사용 감지(Replay Detection):**
- 이미 사용(rotated)된 Refresh Token이 다시 사용되면 → 토큰 탈취 의심 → 해당 사용자의 모든 세션 즉시 무효화
- Redis에 `used_refresh:{jti}` 키를 짧은 TTL(예: 7일)로 저장하여 재사용 감지

### 3.5 다중 기기 세션 관리 (D-05)

**Redis 키 구조:**
```
session:{user_id}                    # Sorted Set
  member: {device_id}
  score:  {login_timestamp}
```

**로직:**
1. 새 로그인 시 `ZADD session:{user_id} {timestamp} {device_id}`
2. `ZCARD session:{user_id}`로 세션 수 확인
3. 세션 수 > 3이면 `ZPOPMIN session:{user_id}`로 가장 오래된 세션 제거
4. 제거된 세션의 Refresh Token도 Redis에서 삭제

**Refresh Token 저장:**
```
refresh:{user_id}:{device_id}       # String
  value: {refresh_token_jti}
  TTL:   30 days
```

### 3.6 Token Refresh Flow (Gateway)

```
POST /auth/refresh
Body: { refresh_token: "..." }

1. Decode refresh_token (검증 없이 payload 추출)
2. payload에서 user_id, device_id, jti 추출
3. Redis에서 refresh:{user_id}:{device_id} 조회
4. 저장된 jti와 요청의 jti 비교
5. 불일치 → 재사용 감지 → 해당 사용자 모든 세션 무효화 + 401 반환
6. 일치 → 새 access_token + 새 refresh_token 생성
7. Redis 업데이트: 새 jti 저장, 이전 jti를 used_refresh에 기록
8. 응답: { access_token, refresh_token }
```

---

## 4. Rust Backend: saju-user Crate 설계

### 4.1 UserRepository 확장

현재 `repository.rs`는 빈 scaffold. 아래 메서드 구현 필요:

```rust
impl UserRepository {
    // 소셜 프로바이더로 사용자 조회
    async fn find_by_provider(&self, provider: &str, provider_id: &str) -> Result<Option<User>>;

    // 새 사용자 생성 (소셜 로그인 최초 시)
    async fn create(&self, input: CreateUserInput) -> Result<User>;

    // 사용자 ID로 조회
    async fn find_by_id(&self, id: UserId) -> Result<Option<User>>;

    // 생년월일시 프로필 업데이트
    async fn update_profile(&self, id: UserId, input: UpdateProfileInput) -> Result<User>;

    // 사용자 삭제 (PIPA 준수: 데이터 삭제 요청)
    async fn delete(&self, id: UserId) -> Result<()>;
}
```

### 4.2 도메인 모델

**기존 types.rs 활용:**
- `UserId` -- 이미 정의됨
- `CalendarType` -- 이미 정의됨 (Solar, Lunar { is_leap_month })
- `BirthDateTime` -- 이미 정의됨 (date, time: Option, calendar_type)

**추가 필요 타입:**
```rust
// User 엔티티
struct User {
    id: UserId,
    provider: String,
    provider_id: String,
    email: Option<String>,
    nickname: Option<String>,
    birth_date: Option<NaiveDate>,
    birth_time: Option<NaiveTime>,  // None = "시간 모름"
    birth_type: CalendarType,
    gender: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

// 소셜 로그인 후 사용자 생성 입력
struct CreateUserInput {
    provider: String,
    provider_id: String,
    email: Option<String>,
    nickname: Option<String>,
}

// 생년월일시 프로필 업데이트 입력
struct UpdateProfileInput {
    birth_date: Option<NaiveDate>,
    birth_time: Option<NaiveTime>,
    birth_type: CalendarType,
    gender: Option<String>,
    nickname: Option<String>,
}
```

### 4.3 Axum 핸들러 추가 (saju-api)

**Internal API (Gateway -> Backend):**
- `POST /internal/users/find-or-create` -- 소셜 로그인 사용자 조회/생성
- `GET /internal/users/:id` -- 사용자 정보 조회
- `PUT /internal/users/:id/profile` -- 프로필 업데이트

**Internal API 보안**: Gateway-Backend 간 통신은 Docker 네트워크 내부. 추가로 `X-Internal-Key` 헤더 검증 또는 IP 화이트리스트 적용.

### 4.4 DB 스키마 호환성 확인

기존 `users` 테이블(20260326000001_create_users.sql):
- `provider` CHECK: `('kakao', 'naver', 'apple', 'google')` -- 4개 프로바이더 지원
- `birth_date DATE`, `birth_time TIME` -- NaiveDate, NaiveTime 매핑
- `birth_type VARCHAR(10)` CHECK: `('solar', 'lunar')` -- CalendarType 매핑
- `is_leap_month BOOLEAN` -- 윤달 플래그
- UNIQUE(provider, provider_id) -- 동일 프로바이더 중복 가입 방지

**추가 마이그레이션 필요 여부**: 현재 스키마로 Phase 2 요구사항 충족 가능. 추가 마이그레이션 불필요.

---

## 5. TS Gateway: Auth 미들웨어 & 라우트

### 5.1 Auth 미들웨어 설계

```typescript
// middleware/auth.ts -- 기존 logger.ts, error-handler.ts 패턴 따름
const authMiddleware: MiddlewareHandler = async (c, next) => {
  const authHeader = c.req.header('Authorization');
  // Bearer token 추출 → jose로 RS256 검증 → payload를 context에 저장
  // 실패 시 401 반환
  await next();
};
```

**미들웨어 적용 범위**:
- `/auth/*` 라우트: 미들웨어 미적용 (로그인/리프레시는 인증 불필요)
- `/users/*`, `/saju/*`, `/readings/*` 등: 미들웨어 적용

### 5.2 Auth 라우트 구조

```
POST /auth/login          -- 소셜 로그인 (토큰 검증 + JWT 발급)
POST /auth/refresh        -- Access Token 재발급
POST /auth/logout         -- 로그아웃 (세션 무효화)
GET  /users/me            -- 현재 사용자 정보 조회
PUT  /users/me/profile    -- 생년월일시 프로필 업데이트
```

### 5.3 소셜 토큰 검증 서비스

```
services/gateway/src/
  services/
    social-auth.ts          -- 프로바이더별 토큰 검증 로직
    jwt.ts                  -- JWT 생성/검증 유틸리티
    session.ts              -- Redis 세션 관리
  routes/
    auth.ts                 -- /auth/* 라우트
    users.ts                -- /users/* 라우트
  validators/
    auth.ts                 -- Zod 스키마 (login request, refresh request)
    users.ts                -- Zod 스키마 (profile update)
```

### 5.4 Gateway-Backend 통신

기존 `app.ts` 패턴을 확장:
```typescript
// app.ts에서 auth, users 라우트 마운트
app.route("/auth", authRoutes);
app.route("/users", usersRoutes);  // auth 미들웨어 적용
```

Gateway에서 Rust Backend로의 HTTP 호출: `fetch()` (Node.js 20+ 내장) 또는 lightweight HTTP client. `RUST_BACKEND_URL` 환경변수 사용 (이미 Phase 1에서 설정됨).

---

## 6. Flutter: Auth 화면 & 상태 관리

### 6.1 화면 구성

**로그인 화면** (`features/auth/presentation/login_screen.dart`):
- 4개 소셜 로그인 버튼 동등 크기 배치 (D-01)
- 카카오(노란색), 네이버(초록색), Apple(검정/흰색), Google(흰색) 브랜드 가이드라인 준수
- 로그인 실패 시 하단 토스트 메시지 (D-03)

**생년월일시 입력 화면** (`features/auth/presentation/birth_input_screen.dart`):
- 년/월/일/시 각각 스크롤 휠 피커 (D-08)
- `CupertinoPicker` 또는 커스텀 `ListWheelScrollView` 위젯
- 양력(기본) / 음력 토글 스위치 (D-09)
- 음력 선택 시 윤달 체크박스 표시 (D-09)
- "시간 모름" 버튼 (D-10)
- 년도 범위: 1920-2024 (현실적 범위)
- 시간 범위: 자시(23-01)~해시(21-23) 12시진 또는 24시간 표기

**프로필 수정 화면** (Claude's Discretion):
- 생년월일시 입력 화면 재사용 (기존 값 pre-fill)
- 설정 화면에서 접근 가능

### 6.2 Riverpod 상태 관리

```dart
// features/auth/data/auth_repository.dart
// features/auth/application/auth_notifier.dart (AsyncNotifier)
// features/auth/presentation/auth_state.dart
```

**AuthState:**
```dart
enum AuthStatus { initial, authenticated, unauthenticated, needsProfile }
```

- `initial`: 앱 시작 시 (토큰 확인 중)
- `authenticated`: 로그인 완료 + 프로필 입력 완료
- `unauthenticated`: 미로그인 또는 로그아웃
- `needsProfile`: 로그인 완료 + 생년월일시 미입력 (신규 가입, D-02)

### 6.3 go_router Auth Guard

현재 `app_router.dart`에 placeholder 라우트만 존재. 확장 필요:

```dart
GoRouter(
  initialLocation: '/',
  redirect: (context, state) {
    final authState = ref.read(authProvider);
    final isLoginRoute = state.uri.path == '/login';
    final isBirthInputRoute = state.uri.path == '/birth-input';

    if (authState == AuthStatus.unauthenticated && !isLoginRoute) {
      return '/login';
    }
    if (authState == AuthStatus.needsProfile && !isBirthInputRoute) {
      return '/birth-input';
    }
    if (authState == AuthStatus.authenticated && isLoginRoute) {
      return '/';
    }
    return null;
  },
  routes: [
    GoRoute(path: '/login', ...),
    GoRoute(path: '/birth-input', ...),
    GoRoute(path: '/', ...),
  ],
);
```

### 6.4 Token Storage & Auto-Login (D-06, AUTH-03)

```dart
// flutter_secure_storage 사용
// 키: 'access_token', 'refresh_token'

// 앱 시작 시 (main.dart 또는 AuthNotifier 초기화):
1. flutter_secure_storage에서 refresh_token 읽기
2. refresh_token 존재 시 → POST /auth/refresh 호출
3. 성공 → authenticated 상태 전환
4. 실패 (401) → 토큰 삭제, unauthenticated 상태 전환
5. refresh_token 없음 → unauthenticated 상태 전환
```

### 6.5 Dio Interceptor (자동 토큰 주입 & 갱신)

```dart
class AuthInterceptor extends Interceptor {
  // onRequest: Authorization: Bearer {access_token} 헤더 추가
  // onError: 401 응답 시 자동으로 refresh 시도 → 성공하면 원래 요청 재시도
}
```

---

## 7. Logout Flow (AUTH-04)

### 7.1 전체 흐름

```
Flutter                        TS Gateway                    Redis
  |                              |                              |
  |-- POST /auth/logout -------->|                              |
  |   Authorization: Bearer xxx  |                              |
  |                              |-- 1. JWT에서 user_id,        |
  |                              |   device_id 추출             |
  |                              |                              |
  |                              |-- 2. session:{user_id}에서   |
  |                              |   {device_id} 제거 --------->|
  |                              |                              |
  |                              |-- 3. refresh:{user_id}:      |
  |                              |   {device_id} 삭제 --------->|
  |                              |                              |
  |<-- 200 OK ------------------|                              |
  |                              |                              |
  |-- 4. flutter_secure_storage  |                              |
  |   토큰 삭제                   |                              |
  |                              |                              |
  |-- 5. AuthState →             |                              |
  |   unauthenticated           |                              |
  |   → go_router /login 리다이렉트                              |
```

### 7.2 "모든 기기 로그아웃" 옵션

추후 프로필 설정에서 제공 가능:
- `POST /auth/logout-all`
- Redis에서 `session:{user_id}` 키 전체 삭제 + 모든 `refresh:{user_id}:*` 삭제

---

## 8. Error Handling Strategy

### 8.1 소셜 로그인 에러 시나리오 (D-03)

| 시나리오 | 원인 | 클라이언트 처리 |
|---------|------|----------------|
| 소셜 SDK 에러 | 사용자 취소, 네트워크 오류 | 하단 토스트: "로그인에 실패했습니다. 다시 시도해주세요" |
| 소셜 토큰 만료 | SDK에서 받은 토큰이 Gateway 도착 전 만료 | 자동 재시도 1회 → 실패 시 토스트 |
| 서버 검증 실패 | 소셜 프로바이더 API 장애 | 토스트: "일시적인 오류가 발생했습니다" |
| 서버 내부 에러 | DB 장애, Redis 장애 | 토스트: "서버 오류. 잠시 후 다시 시도해주세요" |
| 이미 다른 프로바이더로 가입 | 동일 이메일, 다른 소셜 로그인 | 토스트: "이미 {provider}로 가입된 이메일입니다" |

### 8.2 토큰 갱신 에러

| 시나리오 | 처리 |
|---------|------|
| Access Token 만료 | Dio Interceptor가 자동으로 Refresh 시도 |
| Refresh Token 만료 | 자동 로그아웃 → 로그인 화면 이동 |
| Refresh Token 재사용 감지 | 서버가 모든 세션 무효화 → 강제 로그아웃 + 보안 알림 토스트 |
| Refresh 중 네트워크 에러 | 재시도 후 실패 시 로그아웃 |

---

## 9. Security Considerations

### 9.1 PII 보호 (PITFALLS.md - Security Mistakes)

- **birth_date, birth_time**: 한국 문화에서 민감 개인정보. 개인정보보호법(PIPA) 준수 필요
- **Phase 2 범위**: DB 컬럼 수준 암호화는 미구현. 전송 중 보안(HTTPS/TLS)으로 보호
- **향후 과제**: 앱 수준 AES-256 암호화 적용 시 birth_date/birth_time 컬럼 타입 변경 필요 (DATE/TIME → BYTEA 또는 VARCHAR)
- **로깅 규칙**: birth_date, birth_time을 로그에 절대 출력하지 않음

### 9.2 토큰 보안

- Access Token: 짧은 수명(15분)으로 탈취 피해 최소화
- Refresh Token: 서버사이드 검증(Redis), Rotation으로 재사용 방지
- flutter_secure_storage: iOS Keychain / Android Keystore 사용 (하드웨어 기반 보안)
- HTTPS 전용: 프로덕션에서 모든 API 통신 TLS 필수

### 9.3 Rate Limiting

- `POST /auth/login`: 분당 10회 제한 (브루트포스 방지)
- `POST /auth/refresh`: 분당 20회 제한
- IP 기반 + User-Agent 기반 이중 제한
- 기존 Redis 인프라 활용 (Gateway DB 0)

---

## 10. Testing Strategy

### 10.1 Rust Backend 테스트

| 테스트 | 대상 | 방법 |
|--------|------|------|
| UserRepository 단위 테스트 | CRUD 쿼리 | sqlx::test 매크로 + 테스트 DB |
| 사용자 조회/생성 로직 | find_or_create 로직 | 동일 provider_id 중복 호출 검증 |
| 프로필 업데이트 | 양력/음력/윤달 데이터 | 다양한 CalendarType 조합 |

### 10.2 TS Gateway 테스트

| 테스트 | 대상 | 방법 |
|--------|------|------|
| Auth 미들웨어 | JWT 검증 | Mock RS256 키로 토큰 생성/검증 |
| 소셜 토큰 검증 | 프로바이더별 검증 | 프로바이더 API mock |
| 세션 관리 | Redis 세션 CRUD | ioredis mock 또는 테스트 Redis |
| Refresh Rotation | 토큰 재사용 감지 | 시나리오 기반 통합 테스트 |

### 10.3 Flutter 테스트

| 테스트 | 대상 | 방법 |
|--------|------|------|
| AuthNotifier 단위 테스트 | 상태 전환 로직 | mocktail로 Repository mock |
| 로그인 화면 위젯 테스트 | 버튼 배치, 에러 토스트 | Flutter widget test |
| 생년월일시 입력 | 휠 피커, 양력/음력 토글 | 위젯 테스트 + Golden test |
| Auth Guard | 리다이렉트 로직 | go_router 테스트 유틸리티 |
| Auto-login | 토큰 복원 흐름 | flutter_secure_storage mock |

---

## 11. Key Technical Decisions to Finalize During Planning

### Must Decide Before Implementation

| Decision | Options | Recommendation | Rationale |
|----------|---------|----------------|-----------|
| **JWT 서명 알고리즘** | RS256 vs HS256 | RS256 | Gateway-Backend 분리 아키텍처에서 공개키 검증이 보안상 유리 |
| **RSA 키 관리** | 환경변수 vs 파일 vs JWKS endpoint | JWKS endpoint + 환경변수 fallback | 키 로테이션 용이, 서비스 간 자동 동기화 |
| **네이버 Flutter SDK** | flutter_naver_login vs 직접 OAuth2 구현 | flutter_naver_login (커뮤니티 패키지) | 빠른 구현, 네이버 OAuth2 spec 직접 구현은 비용 대비 이점 없음 |
| **소셜 토큰 검증 위치** | Gateway vs Backend | Gateway | I/O 바운드 작업, TS에서 처리가 자연스러움, jose 라이브러리 활용 |
| **Device ID 생성** | UUID v4 (앱 설치 시) vs 기기 정보 해시 | UUID v4 (flutter_secure_storage 저장) | 프라이버시 친화적, IDFA/GAID 의존 없음 |
| **이메일 중복 처리** | 동일 이메일 다른 프로바이더 허용 vs 차단 | 허용 (provider+provider_id 기준 고유성) | Apple 이메일 미제공 사례 대응, 사용자 혼란 방지는 UX로 해결 |
| **생년월일시 피커 타입** | CupertinoPicker vs 커스텀 ListWheelScrollView | CupertinoPicker (iOS) + 커스텀 (Android) | 플랫폼 네이티브 UX 제공 |

### Can Defer to Implementation

- 프로필 수정 화면 세부 레이아웃 (Claude's Discretion)
- 소셜 로그인 에러 메시지 정확한 한국어 문구
- Auth rate limiting 세부 임계값 조정
- 토스트 메시지 디자인/애니메이션 상세

---

## 12. Plan Execution Sequencing

### 의존성 그래프

```
Plan 1: Rust user service (핵심 기반)
  ├── Plan 2: Kakao OAuth (Plan 1 + Gateway auth 인프라)
  ├── Plan 3: Naver OAuth (Plan 1 + Gateway auth 인프라)
  ├── Plan 4: Apple Sign-In (Plan 1 + Gateway auth 인프라)
  └── Plan 5: JWT session (Plan 1 필수, Plan 2-4와 병렬 가능)
      └── Plan 6: Flutter auth 화면 (Plan 5 필요)
          └── Plan 7: Flutter token storage (Plan 6 필요)
              └── Plan 8: Logout flow (Plan 7 필요)
```

**권장 실행 순서:**
1. **Wave 1**: Plan 1 (Rust user service) + Plan 5 (JWT session management) -- 서버 기반 먼저
2. **Wave 2**: Plan 2, 3, 4 병렬 (카카오, 네이버, Apple OAuth) -- 프로바이더별 독립 작업
3. **Wave 3**: Plan 6 (Flutter auth 화면) -- 서버 API 완성 후 클라이언트
4. **Wave 4**: Plan 7 (token storage + auto-login) + Plan 8 (logout) -- 세션 관련 마무리

### 추정 복잡도

| Plan | Complexity | Estimated Effort | Layer |
|------|-----------|------------------|-------|
| 1. Rust user service | Medium | 4-6 hours | Backend |
| 2. Kakao OAuth | Medium | 3-4 hours | Gateway + Flutter SDK setup |
| 3. Naver OAuth | Medium | 3-4 hours | Gateway + Flutter SDK setup |
| 4. Apple Sign-In | Medium-High | 4-5 hours | Gateway + Flutter + Apple 설정 |
| 5. JWT session management | Medium-High | 4-6 hours | Gateway (JWT + Redis) |
| 6. Flutter auth screens | Medium-High | 5-7 hours | Flutter UI + 상태 관리 |
| 7. Token storage + auto-login | Medium | 3-4 hours | Flutter |
| 8. Logout flow | Low-Medium | 2-3 hours | All layers |

**Total estimated effort**: 28-39 hours

---

## 13. Pitfalls Relevant to Phase 2

From PITFALLS.md:

1. **Apple 최초 로그인 시에만 이름/이메일 제공**: Apple Sign-In은 첫 로그인 때만 사용자 정보를 반환한다. 이 정보를 저장하지 않으면 영구 유실. 반드시 첫 로그인 응답에서 email/name을 추출하여 DB에 저장.

2. **카카오톡 미설치 기기 대응**: `kakao_flutter_sdk`의 `loginWithKakaoTalk()`은 카카오톡 앱 미설치 시 실패한다. `isKakaoTalkInstalled()` 체크 후 `loginWithKakaoAccount()` (웹 로그인)으로 fallback 해야 한다.

3. **네이버 Flutter SDK 성숙도**: 공식 SDK가 아닌 커뮤니티 패키지. 버전 호환성, 유지보수 상태 확인 필요. 대안으로 직접 OAuth2 웹뷰 구현도 검토.

4. **PII 로깅 방지**: birth_date/birth_time이 로그에 노출되지 않도록 모든 로깅 포인트에서 마스킹. `tracing` (Rust) / `pino` (TS) 로거에 필터 적용.

5. **Android Google Sign-In SHA-1 설정**: `google-services.json`에 디버그/릴리즈 SHA-1 인증서 핑거프린트 등록 필요. 미등록 시 런타임 에러.

6. **Refresh Token 재사용 공격**: Rotation 없이 Refresh Token을 관리하면 토큰 탈취 시 30일간 무제한 접근 가능. Rotation + 재사용 감지 필수.

---

## 14. Success Verification Checklist

After Phase 2 implementation, verify:

- [ ] 카카오 로그인으로 신규 가입 → DB에 사용자 생성 확인 (AUTH-01)
- [ ] 네이버 로그인으로 신규 가입 → DB에 사용자 생성 확인 (AUTH-01)
- [ ] Apple Sign-In으로 신규 가입 → DB에 사용자 생성 확인 (AUTH-01)
- [ ] Google Sign-In으로 신규 가입 → DB에 사용자 생성 확인 (AUTH-01)
- [ ] 신규 가입 후 생년월일시 입력 화면 자동 이동 (D-02)
- [ ] 양력 생년월일 저장 → DB 확인 (AUTH-02)
- [ ] 음력 + 윤달 생년월일 저장 → DB 확인 (AUTH-02)
- [ ] "시간 모름"으로 저장 → birth_time NULL 확인 (D-10)
- [ ] 앱 종료 후 재시작 → 자동 로그인 성공 (AUTH-03)
- [ ] Access Token 만료 → 자동 Refresh → API 호출 성공 (AUTH-03)
- [ ] 로그아웃 → 로그인 화면 이동 + 이후 API 호출 401 (AUTH-04)
- [ ] 4번째 기기 로그인 → 가장 오래된 세션 만료 (D-05)
- [ ] 소셜 로그인 실패 → 하단 토스트 표시 + 재시도 가능 (D-03)
- [ ] Refresh Token 재사용 → 모든 세션 무효화 (보안)
- [ ] 생년월일시가 API 로그에 노출되지 않음 (보안)

---

*Research completed: 2026-03-26*
*Phase: 02-authentication-user-management*
