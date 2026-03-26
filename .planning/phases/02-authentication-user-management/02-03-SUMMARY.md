---
phase: 02-authentication-user-management
plan: 03
subsystem: auth
tags: [flutter, riverpod, go_router, dio, kakao, naver, apple, google, social-login, flutter_secure_storage]

# Dependency graph
requires:
  - phase: 01-project-infrastructure-database
    provides: Flutter project structure, pubspec.yaml, app_router, app_theme
  - phase: 02-authentication-user-management (plan 01)
    provides: Rust user model, user repository, JWT service
  - phase: 02-authentication-user-management (plan 02)
    provides: TS Gateway auth endpoints (/auth/login, /auth/refresh, /auth/logout, /users/me)
provides:
  - Flutter login screen with 4 social login buttons (Kakao, Naver, Apple, Google)
  - Birth datetime input screen with wheel pickers and solar/lunar toggle
  - AuthState/AuthNotifier Riverpod state management
  - TokenStorage for secure access/refresh token persistence
  - SocialAuthService with 4 provider SDK integrations
  - AuthApiClient for Gateway API communication
  - AuthRepository orchestrating auth flow
  - Dio AuthInterceptor for automatic token injection and 401 refresh
  - go_router auth guard with redirect logic
  - Auto-login on app restart via stored refresh token
affects: [phase-05-ai-saju, phase-06-subscription, phase-07-quotas, phase-08-content]

# Tech tracking
tech-stack:
  added: [flutter_naver_login, uuid, fluttertoast]
  patterns: [Riverpod AsyncNotifier for auth state, go_router redirect guard, Dio interceptor for token management, feature-based directory structure]

key-files:
  created:
    - apps/mobile/lib/features/auth/domain/auth_state.dart
    - apps/mobile/lib/features/auth/domain/user_model.dart
    - apps/mobile/lib/features/auth/data/token_storage.dart
    - apps/mobile/lib/features/auth/data/social_auth_service.dart
    - apps/mobile/lib/features/auth/data/auth_api_client.dart
    - apps/mobile/lib/features/auth/data/auth_repository.dart
    - apps/mobile/lib/features/auth/application/auth_notifier.dart
    - apps/mobile/lib/features/auth/presentation/login_screen.dart
    - apps/mobile/lib/features/auth/presentation/birth_input_screen.dart
    - apps/mobile/lib/features/auth/presentation/widgets/social_login_button.dart
    - apps/mobile/lib/features/auth/presentation/widgets/birth_wheel_picker.dart
    - apps/mobile/lib/core/network/auth_interceptor.dart
    - apps/mobile/lib/core/network/dio_client.dart
  modified:
    - apps/mobile/pubspec.yaml
    - apps/mobile/lib/core/router/app_router.dart
    - apps/mobile/lib/main.dart

key-decisions:
  - "AuthNotifierListenable adapter bridges Riverpod to go_router refreshListenable"
  - "Plain Dio instance for auth endpoints, interceptor-equipped Dio for protected endpoints"
  - "Provider override pattern for injecting AuthApiClient with actual Dio instance"

patterns-established:
  - "Feature-based directory: data/domain/application/presentation per feature"
  - "Riverpod AsyncNotifier pattern for async state management"
  - "Dio interceptor pattern for automatic token injection and 401 refresh"
  - "go_router redirect guard pattern for auth-based navigation"
  - "ConsumerStatefulWidget for screens with local form state + Riverpod access"

requirements-completed: [AUTH-01, AUTH-02, AUTH-03]

# Metrics
duration: 6min
completed: 2026-03-26
---

# Phase 2 Plan 3: Flutter Auth Screens Summary

**Flutter social login (Kakao/Naver/Apple/Google) with birth datetime wheel pickers, Riverpod AsyncNotifier auth state, Dio token interceptor, and go_router auth guard**

## Performance

- **Duration:** 6 min
- **Started:** 2026-03-26T13:10:06Z
- **Completed:** 2026-03-26T13:16:17Z
- **Tasks:** 7/7
- **Files modified:** 16

## Accomplishments
- Login screen with 4 social provider buttons in brand colors (Kakao yellow, Naver green, Apple black, Google white)
- Birth datetime input with CupertinoPicker wheel pickers, solar/lunar toggle, leap month checkbox, and "time unknown" option
- Complete Riverpod-based auth state management with 4-state transitions (initial -> authenticated/unauthenticated/needsProfile)
- Dio AuthInterceptor for automatic Bearer token injection and transparent 401 refresh
- go_router auth guard redirecting between login, birth-input, and home screens based on auth state
- Auto-login on app restart by reading stored refresh token from flutter_secure_storage

## Task Commits

Each task was committed atomically:

1. **Task 03.1: Add dependencies and create project structure** - `9dd804b` (chore)
2. **Task 03.2: Implement domain models and token storage** - `66c24f6` (feat)
3. **Task 03.3: Implement social auth service and API client** - `0fded76` (feat)
4. **Task 03.4: Implement AuthRepository and AuthNotifier** - `3a81ef8` (feat)
5. **Task 03.5: Build login screen with social buttons** - `752a9d2` (feat)
6. **Task 03.6: Build birth datetime input screen** - `2792807` (feat)
7. **Task 03.7: Implement Dio client, AuthInterceptor, go_router auth guard** - `6623900` (feat)

## Files Created/Modified
- `apps/mobile/pubspec.yaml` - Added flutter_naver_login, uuid, fluttertoast deps
- `apps/mobile/lib/features/auth/domain/auth_state.dart` - AuthStatus enum (4 states) and AuthState class
- `apps/mobile/lib/features/auth/domain/user_model.dart` - Freezed UserModel with hasProfile getter
- `apps/mobile/lib/features/auth/data/token_storage.dart` - Secure token storage with device ID
- `apps/mobile/lib/features/auth/data/social_auth_service.dart` - 4 provider SDK integrations
- `apps/mobile/lib/features/auth/data/auth_api_client.dart` - Gateway API client (login, refresh, logout, getMe, updateProfile)
- `apps/mobile/lib/features/auth/data/auth_repository.dart` - Orchestrator for auth flow
- `apps/mobile/lib/features/auth/application/auth_notifier.dart` - Riverpod AsyncNotifier with providers
- `apps/mobile/lib/features/auth/presentation/login_screen.dart` - Login screen with 4 social buttons
- `apps/mobile/lib/features/auth/presentation/birth_input_screen.dart` - Birth datetime input screen
- `apps/mobile/lib/features/auth/presentation/widgets/social_login_button.dart` - Branded social button widget
- `apps/mobile/lib/features/auth/presentation/widgets/birth_wheel_picker.dart` - CupertinoPicker wheel widget
- `apps/mobile/lib/core/network/auth_interceptor.dart` - Dio interceptor for Bearer token and 401 refresh
- `apps/mobile/lib/core/network/dio_client.dart` - Dio factory with providers
- `apps/mobile/lib/core/router/app_router.dart` - Auth-aware go_router with redirect guard
- `apps/mobile/lib/main.dart` - Kakao SDK init, provider overrides, ConsumerWidget

## Decisions Made
- AuthNotifierListenable adapter to bridge Riverpod auth state changes to go_router's refreshListenable (go_router requires Listenable, not Riverpod provider)
- Separate plain Dio instance for auth endpoints (no interceptor needed for login/refresh) vs interceptor-equipped Dio for protected endpoints
- Provider override pattern: authApiClientProvider throws by default, overridden in ProviderScope with actual Dio-backed instance
- Korean error messages in AuthNotifier for user-facing login failures

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered

None.

## User Setup Required

None - no external service configuration required. Social login SDK keys will need to be configured in `.env` and platform-specific files (Info.plist, AndroidManifest.xml) before testing on device.

## Known Stubs

- `apps/mobile/lib/features/auth/domain/user_model.dart` - freezed generated files (user_model.freezed.dart, user_model.g.dart) need `build_runner` to generate; will be generated when Flutter toolchain runs
- Home screen is a placeholder (`_HomeScreenPlaceholder`) - will be implemented in a future phase

## Next Phase Readiness
- Flutter auth UI and state management complete
- Ready for Plan 02-04 (Flutter auth integration tests) and Plan 02-05 (end-to-end auth flow)
- Social SDK native configuration (API keys, URL schemes) needed before on-device testing

## Self-Check: PASSED

All 15 created files verified present. All 7 task commits verified in git log.

---
*Phase: 02-authentication-user-management*
*Completed: 2026-03-26*
