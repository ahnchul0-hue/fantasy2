---
phase: 05-ai-integration-basic-saju-reading
plan: 06
subsystem: ui
tags: [flutter, riverpod, freezed, sse, streaming, saju, manseryeok, dio]

# Dependency graph
requires:
  - phase: 05-ai-integration-basic-saju-reading
    provides: Rust saju API endpoints (05-04), Gateway SSE proxy (05-05)
  - phase: 02-authentication-user-management
    provides: Auth interceptor, Dio client, Riverpod patterns
provides:
  - Flutter domain models for saju data (FiveElement, TenGod, PillarData, ManseryeokData, SajuReading)
  - SSE parser for Dio stream responses
  - SajuApiClient with manseryeok + streaming reading endpoints
  - SajuReadingNotifier with full streaming state management
  - ManseryeokScreen with traditional pillar table and element chart
  - SajuReadingScreen with streaming text display and blinking cursor
  - go_router routes for /saju/manseryeok and /saju/reading
affects: [06-subscription-payment, 08-content-expansion, 09-visual-experience]

# Tech tracking
tech-stack:
  added: [analyzer_plugin ^0.13.0 (dependency override for build_runner compatibility)]
  patterns: [SSE stream parsing, StateNotifier streaming state machine, compact/full widget variants]

key-files:
  created:
    - apps/mobile/lib/features/saju/domain/five_element.dart
    - apps/mobile/lib/features/saju/domain/ten_god.dart
    - apps/mobile/lib/features/saju/domain/saju_profile_model.dart
    - apps/mobile/lib/features/saju/domain/saju_reading_model.dart
    - apps/mobile/lib/features/saju/data/sse_parser.dart
    - apps/mobile/lib/features/saju/data/saju_api_client.dart
    - apps/mobile/lib/features/saju/application/saju_reading_notifier.dart
    - apps/mobile/lib/features/saju/presentation/manseryeok_screen.dart
    - apps/mobile/lib/features/saju/presentation/saju_reading_screen.dart
    - apps/mobile/lib/features/saju/presentation/widgets/four_pillars_table.dart
    - apps/mobile/lib/features/saju/presentation/widgets/element_chart.dart
    - apps/mobile/lib/features/saju/presentation/widgets/streaming_text.dart
  modified:
    - apps/mobile/lib/core/router/app_router.dart
    - apps/mobile/pubspec.yaml

key-decisions:
  - "analyzer_plugin ^0.13.0 dependency override to fix build_runner compilation with analyzer 7.6.0"
  - "Dio ResponseType.stream with ResponseBody.stream for SSE parsing (not raw Stream<List<int>>)"
  - "StateNotifier pattern (not AsyncNotifier) for fine-grained streaming state control"
  - "Compact/full mode variants on FourPillarsTable for embedding in reading screen"
  - "SelectableText for AI interpretation output so users can copy content"

patterns-established:
  - "SSE parsing pattern: parseSseStream() consuming Dio ResponseBody.stream"
  - "Streaming state machine: idle -> computingSaju -> streamingInterpretation -> complete"
  - "D-09 color palette via FiveElement.color enum extension"
  - "Traditional pillar display: right-to-left 시주/일주/월주/년주 column order"

requirements-completed: [SAJU-01, SAJU-05, SAJU-06]

# Metrics
duration: 12min
completed: 2026-03-27
---

# Plan 05-06: Flutter manseryeok + AI reading screens with SSE streaming text, D-09 color palette, and traditional pillar table

**Flutter screens for saju pillar display (만세력) and AI streaming interpretation with D-09 ohaeng colors, SSE parser, and Riverpod state management**

## Performance

- **Duration:** 12 min
- **Started:** 2026-03-27T04:20:07Z
- **Completed:** 2026-03-27T04:32:07Z
- **Tasks:** 5
- **Files created:** 12
- **Files modified:** 2

## Accomplishments
- Full domain model layer: FiveElement, TenGod, PillarData, ManseryeokData, SajuReading with freezed code generation
- SSE stream parser consuming Dio ResponseBody for real-time AI text streaming
- SajuReadingNotifier with streaming state machine (idle -> computing -> streaming -> complete)
- ManseryeokScreen with traditional 4-pillar table, ohaeng bar chart, collapsible jijanggan, date info
- SajuReadingScreen with compact pillar table, blinking cursor animation, and cached response indicator
- Navigation routes integrated in go_router (/saju/manseryeok, /saju/reading?type=basic)

## Task Commits

Each task was committed atomically:

1. **Task 1: Create domain models for saju data** - `378af80` (feat)
2. **Task 2: Implement SSE parser and saju API client** - `6cb9b30` (feat)
3. **Task 3: Implement Riverpod state management for saju reading** - `5280dfe` (feat)
4. **Task 4: Build manseryeok screen with pillar table** - `7dd2bc0` (feat)
5. **Task 5: Build AI reading screen with streaming text** - `a09dff8` (feat)

## Files Created/Modified

- `features/saju/domain/five_element.dart` - FiveElement enum with hanja, korean, D-09 colors
- `features/saju/domain/ten_god.dart` - TenGod enum with 10 sipsin mappings
- `features/saju/domain/saju_profile_model.dart` - PillarData, HiddenStemData, ManseryeokData freezed models
- `features/saju/domain/saju_reading_model.dart` - SajuReading freezed model
- `features/saju/data/sse_parser.dart` - SseEvent class + parseSseStream() for Dio stream
- `features/saju/data/saju_api_client.dart` - SajuApiClient with 3 methods + Riverpod provider
- `features/saju/application/saju_reading_notifier.dart` - ReadingStatus enum, SajuReadingState, SajuReadingNotifier
- `features/saju/presentation/manseryeok_screen.dart` - Full manseryeok display screen
- `features/saju/presentation/saju_reading_screen.dart` - AI reading screen with streaming
- `features/saju/presentation/widgets/four_pillars_table.dart` - Traditional pillar table (compact/full)
- `features/saju/presentation/widgets/element_chart.dart` - Horizontal bar chart for ohaeng balance
- `features/saju/presentation/widgets/streaming_text.dart` - StreamingText + BlinkingCursor widgets
- `core/router/app_router.dart` - Added /saju/manseryeok and /saju/reading routes
- `pubspec.yaml` - Added analyzer_plugin dependency override

## Decisions Made

- **analyzer_plugin dependency override:** build_runner failed with analyzer 7.6.0 + analyzer_plugin 0.12.0 incompatibility. Added `dependency_overrides: analyzer_plugin: ^0.13.0` to fix.
- **Dio ResponseBody for SSE:** Used `ResponseType.stream` which returns `ResponseBody` (not raw `Stream<List<int>>`), accessed via `response.data!.stream`.
- **StateNotifier over AsyncNotifier:** StreamingText needs fine-grained state updates during SSE streaming. StateNotifier provides synchronous `state = ...` updates more naturally than AsyncNotifier for this pattern.
- **FourPillarsTable compact mode:** Created dual-mode widget (compact=true for reading screen, compact=false for manseryeok screen) to avoid duplicate table implementations.
- **SelectableText for interpretation:** Users should be able to copy AI interpretation text, so used SelectableText instead of regular Text.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] analyzer_plugin build_runner incompatibility**
- **Found during:** Task 1 (build_runner code generation)
- **Issue:** analyzer_plugin 0.12.0 incompatible with analyzer 7.6.0, causing build_runner compilation failure
- **Fix:** Added `dependency_overrides: analyzer_plugin: ^0.13.0` in pubspec.yaml
- **Files modified:** apps/mobile/pubspec.yaml
- **Verification:** `flutter pub run build_runner build` succeeds, all freezed models generated
- **Committed in:** 378af80 (Task 1 commit)

---

**Total deviations:** 1 auto-fixed (1 blocking)
**Impact on plan:** Dependency override necessary for build_runner to function. No scope creep.

## Issues Encountered
- Pre-existing `@JsonKey` `invalid_annotation_target` warnings in freezed models (same pattern as existing auth models). Not a new issue, not fixed.

## User Setup Required
None - no external service configuration required.

## Known Stubs
None - all data flows are wired to real API client endpoints. The screens display whatever the API returns. No hardcoded placeholder data.

## Next Phase Readiness
- Flutter saju feature is ready for integration testing with live API endpoints
- Subscription/payment phase (Phase 6) can add entitlement checks to reading screens
- Content expansion (Phase 8) can add new reading types via readingType parameter
- Visual experience (Phase 9) can enhance pillar table and streaming text with Lottie animations

## Self-Check: PASSED

All 12 created files verified present. All 5 task commits (378af80, 6cb9b30, 5280dfe, 7dd2bc0, a09dff8) verified in git log. Zero analysis errors across saju feature.

---
*Phase: 05-ai-integration-basic-saju-reading*
*Completed: 2026-03-27*
