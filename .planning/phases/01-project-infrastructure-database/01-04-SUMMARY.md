---
phase: 01-project-infrastructure-database
plan: 04
subsystem: ui
tags: [flutter, riverpod, go_router, lottie, dart, mobile, kakao, firebase]

# Dependency graph
requires:
  - phase: 01-project-infrastructure-database
    provides: monorepo directory structure (apps/mobile/ directory)
provides:
  - Flutter project scaffold with Riverpod state management
  - Feature-first directory structure for mobile app
  - Dark/mystical theme configuration for saju app
  - go_router navigation with placeholder routes
  - Strict Dart analysis options
  - All Flutter dependencies declared (auth, payment, notifications, etc.)
affects: [02-auth, 05-ai-integration, 06-subscription, 09-visual-experience]

# Tech tracking
tech-stack:
  added: [flutter_riverpod 2.6.1, go_router 14.x, dio 5.x, lottie 3.x, purchases_flutter 8.x, firebase_core 3.x, firebase_messaging 15.x, kakao_flutter_sdk 1.9.x, freezed 2.x, flutter_secure_storage 9.x]
  patterns: [feature-first directory structure, ProviderScope at root, MaterialApp.router for navigation, dark theme configuration]

key-files:
  created:
    - apps/mobile/pubspec.yaml
    - apps/mobile/lib/main.dart
    - apps/mobile/lib/core/theme/app_theme.dart
    - apps/mobile/lib/core/constants/app_constants.dart
    - apps/mobile/lib/core/router/app_router.dart
    - apps/mobile/analysis_options.yaml
    - apps/mobile/test/widget_test.dart
  modified:
    - apps/mobile/android/app/build.gradle
    - apps/mobile/android/settings.gradle
    - apps/mobile/android/gradle/wrapper/gradle-wrapper.properties

key-decisions:
  - "Used Riverpod 2.6.x instead of 3.x due to Dart 3.6.0 SDK (3.x requires Dart 3.8+)"
  - "Set minSdk to 24 for Android (required by RevenueCat purchases_flutter)"
  - "Bumped AGP to 8.2.2 and Gradle to 8.5 for Java 21 compatibility"

patterns-established:
  - "Feature-first directory: lib/core/, lib/features/{name}/, lib/shared/, lib/data/"
  - "ProviderScope wraps MaterialApp at root for Riverpod state management"
  - "MaterialApp.router pattern for go_router integration"
  - "Dark mystical theme with purple primary (0xFF6B3FA0) and amber accent (0xFFFFB74D)"

requirements-completed: []

# Metrics
duration: 14min
completed: 2026-03-26
---

# Phase 01 Plan 04: Flutter Project Summary

**Flutter project scaffold with Riverpod, go_router, dark mystical theme, 22 dependencies, strict analysis, and passing debug APK build**

## Performance

- **Duration:** 14 min
- **Started:** 2026-03-26T11:26:22Z
- **Completed:** 2026-03-26T11:40:31Z
- **Tasks:** 7
- **Files modified:** 128+ (flutter create) + 14 (build fixes)

## Accomplishments
- Flutter project created at apps/mobile/ with all 22 dependencies from STACK.md
- Feature-first directory structure with 8 feature modules, core, shared, and data layers
- Dark/mystical theme, AppConstants, go_router navigation, and ProviderScope-wrapped main.dart
- Strict analysis options (strict-casts, strict-inference, strict-raw-types)
- 2 widget tests passing, dart analyze clean, flutter build apk --debug succeeds

## Task Commits

Each task was committed atomically:

1. **Task 04.1: Create Flutter project via flutter create** - `ea8b8b4` (feat)
2. **Task 04.2: Update pubspec.yaml with all Phase 1 dependencies** - `2fa0312` (feat)
3. **Task 04.3: Create feature-first directory structure** - `88354ba` (feat)
4. **Task 04.4: Create core theme, constants, router, and main.dart** - `b045281` (feat)
5. **Task 04.5: Create analysis_options.yaml with strict rules** - `34889e9` (feat)
6. **Task 04.6: Create basic widget tests** - `3841287` (test)
7. **Task 04.7: Verify build, analyze, and tests pass** - `0baca98` (fix)

## Files Created/Modified
- `apps/mobile/pubspec.yaml` - Project config with all 22 Flutter dependencies
- `apps/mobile/lib/main.dart` - App entry with ProviderScope + MaterialApp.router
- `apps/mobile/lib/core/theme/app_theme.dart` - Dark mystical theme (purple + amber)
- `apps/mobile/lib/core/constants/app_constants.dart` - App name, version, subscription tiers
- `apps/mobile/lib/core/router/app_router.dart` - go_router with placeholder home route
- `apps/mobile/analysis_options.yaml` - Strict Dart analysis rules
- `apps/mobile/test/widget_test.dart` - 2 widget tests (render + content)
- `apps/mobile/android/app/build.gradle` - Desugaring, minSdk 24, multiDex
- `apps/mobile/android/settings.gradle` - AGP 8.2.2, Kotlin 1.9.22
- `apps/mobile/android/gradle/wrapper/gradle-wrapper.properties` - Gradle 8.5
- `apps/mobile/lib/features/` - 8 feature module directories with .gitkeep
- `apps/mobile/lib/shared/widgets/` - Shared widgets directory
- `apps/mobile/lib/data/{api,models,repositories}/` - Data layer directories

## Decisions Made
- **Riverpod 2.6.x instead of 3.x**: Installed Flutter 3.27.1/Dart 3.6.0 does not support Riverpod 3.x which requires Dart 3.8+. Used flutter_riverpod 2.6.1 and riverpod_generator 2.6.4 which are compatible. Upgrade to 3.x when Flutter is updated.
- **Android minSdk 24**: Required by purchases_flutter (RevenueCat) SDK per their API level requirements.
- **AGP 8.2.2 + Gradle 8.5**: Java 21 on the development machine requires AGP >= 8.2.1. Bumped to 8.2.2 for stability.
- **Core library desugaring enabled**: Required by flutter_local_notifications plugin for Android builds.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Adjusted SDK version constraints for installed Flutter version**
- **Found during:** Task 04.2 (pubspec.yaml update)
- **Issue:** Plan specified sdk: ^3.8.0 and flutter: ">=3.32.0" but installed Flutter is 3.27.1/Dart 3.6.0
- **Fix:** Used sdk: ^3.6.0, downgraded riverpod packages from 3.x to 2.6.x series
- **Files modified:** apps/mobile/pubspec.yaml
- **Verification:** flutter pub get succeeds with all dependencies resolved
- **Committed in:** 2fa0312 (Task 04.2 commit)

**2. [Rule 3 - Blocking] Bumped Android Gradle Plugin for webkit dependency**
- **Found during:** Task 04.7 (build verification)
- **Issue:** androidx.webkit:1.14.0 requires AGP >= 8.1.1, project had 8.1.0
- **Fix:** Bumped AGP to 8.2.2, Gradle to 8.5, Kotlin to 1.9.22
- **Files modified:** apps/mobile/android/settings.gradle, apps/mobile/android/gradle/wrapper/gradle-wrapper.properties
- **Verification:** flutter build apk --debug succeeds
- **Committed in:** 0baca98 (Task 04.7 commit)

**3. [Rule 3 - Blocking] Enabled core library desugaring for flutter_local_notifications**
- **Found during:** Task 04.7 (build verification)
- **Issue:** flutter_local_notifications requires desugaring but it was not enabled
- **Fix:** Added coreLibraryDesugaringEnabled + desugar_jdk_libs dependency, set minSdk to 24
- **Files modified:** apps/mobile/android/app/build.gradle
- **Verification:** flutter build apk --debug succeeds
- **Committed in:** 0baca98 (Task 04.7 commit)

**4. [Rule 3 - Blocking] Fixed AGP/Java 21 compatibility**
- **Found during:** Task 04.7 (build verification, 2nd attempt)
- **Issue:** AGP 8.2.0 incompatible with Java 21 (jlink transform failure)
- **Fix:** Bumped AGP from 8.2.0 to 8.2.2
- **Files modified:** apps/mobile/android/settings.gradle
- **Verification:** flutter build apk --debug succeeds
- **Committed in:** 0baca98 (Task 04.7 commit)

---

**Total deviations:** 4 auto-fixed (4 blocking issues)
**Impact on plan:** All auto-fixes necessary for build compatibility with the installed Flutter/Dart/Java environment. No scope creep. Riverpod 2.6.x provides equivalent functionality to 3.x and will be upgraded when Flutter is updated.

## Issues Encountered
- pubspec.lock is gitignored by the monorepo .gitignore, so it is not tracked (standard practice for apps in monorepos)
- Java source/target warnings (value 8 is obsolete) are non-blocking and will resolve with future Kotlin/AGP updates

## Known Stubs
None - all files contain real implementation appropriate for Phase 1 scaffold.

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- Flutter scaffold complete, ready for feature development in Phase 2 (Auth) and beyond
- Feature module directories ready for auth, saju, compatibility, daily_fortune, monthly, consultation, onboarding, subscription
- Theme, constants, and router established as patterns for all future UI work
- Note: When Flutter is upgraded to 3.32+/Dart 3.8+, update Riverpod from 2.6.x to 3.x

## Self-Check: PASSED

All 7 key files verified present. All 7 commit hashes verified in git log.

---
*Phase: 01-project-infrastructure-database*
*Completed: 2026-03-26*
