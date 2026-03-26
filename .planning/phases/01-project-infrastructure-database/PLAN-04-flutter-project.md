# Plan 04: Set Up Flutter Project

```yaml
wave: 2
depends_on: ["PLAN-01-monorepo-structure"]
files_modified:
  - apps/mobile/pubspec.yaml
  - apps/mobile/analysis_options.yaml
  - apps/mobile/lib/main.dart
  - apps/mobile/lib/core/theme/app_theme.dart
  - apps/mobile/lib/core/constants/app_constants.dart
  - apps/mobile/lib/core/router/app_router.dart
  - apps/mobile/lib/features/.gitkeep
  - apps/mobile/lib/shared/.gitkeep
  - apps/mobile/lib/data/.gitkeep
  - apps/mobile/assets/lottie/.gitkeep
  - apps/mobile/assets/images/.gitkeep
autonomous: true
requirements: []
```

## Goal

Create the Flutter project scaffold with Riverpod 3.x, go_router, Lottie dependency declarations, core theme/constants, feature-first directory structure, and strict analysis options. `flutter build apk --debug` must succeed.

## must_haves

- Flutter project created at `apps/mobile/` via `flutter create`
- `pubspec.yaml` declares all dependencies from STACK.md
- Feature-first directory structure: `lib/core/`, `lib/features/`, `lib/shared/`, `lib/data/`
- `analysis_options.yaml` with strict rules (D-07)
- Riverpod `ProviderScope` wrapping MaterialApp in main.dart
- `go_router` configuration with placeholder routes
- Theme configuration with app colors and typography
- `flutter build apk --debug` succeeds
- `flutter test` passes with at least one widget test
- `dart analyze --fatal-infos` passes clean

## Tasks

<task id="04.1">
<title>Create Flutter project via flutter create</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 5: Flutter App)
</read_first>
<action>
Run from project root:

```bash
cd apps
flutter create --org com.sajucheonmyeong --project-name saju_app mobile
```

This creates the standard Flutter scaffold at `apps/mobile/`. After creation, remove the default counter app code from `lib/main.dart` (it will be replaced in task 04.4).
</action>
<acceptance_criteria>
- `test -f apps/mobile/pubspec.yaml && echo "exists"` outputs "exists"
- `test -f apps/mobile/lib/main.dart && echo "exists"` outputs "exists"
- `grep "name: saju_app" apps/mobile/pubspec.yaml` confirms project name
- `test -d apps/mobile/android && echo "exists"` confirms Android directory
- `test -d apps/mobile/ios && echo "exists"` confirms iOS directory
</acceptance_criteria>
</task>

<task id="04.2">
<title>Update pubspec.yaml with all Phase 1 dependencies</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/apps/mobile/pubspec.yaml (current state after flutter create)
- /Users/ahnchul0/Downloads/saju/.planning/research/STACK.md (Flutter Mobile App Stack section)
</read_first>
<action>
Replace the `pubspec.yaml` dependencies section to include all declared dependencies from STACK.md. The full file should contain:

```yaml
name: saju_app
description: "AI-powered Korean fortune-telling (사주) mobile application"
publish_to: 'none'
version: 0.1.0+1

environment:
  sdk: ^3.8.0
  flutter: ">=3.32.0"

dependencies:
  flutter:
    sdk: flutter

  # State management
  flutter_riverpod: ^3.0.0
  riverpod_annotation: ^2.6.0

  # Navigation
  go_router: ^14.0.0

  # Networking
  dio: ^5.7.0

  # Animation
  lottie: ^3.1.0

  # Image handling
  cached_network_image: ^3.4.0

  # In-app purchases
  purchases_flutter: ^8.0.0

  # Push notifications
  firebase_core: ^3.0.0
  firebase_messaging: ^15.0.0
  flutter_local_notifications: ^18.0.0

  # Auth
  flutter_secure_storage: ^9.2.0
  sign_in_with_apple: ^6.1.0
  google_sign_in: ^6.2.0
  kakao_flutter_sdk: ^1.9.0

  # Data models
  freezed_annotation: ^2.4.0
  json_annotation: ^4.9.0

  # Utilities
  intl: ^0.19.0
  flutter_dotenv: ^5.2.0

dev_dependencies:
  flutter_test:
    sdk: flutter

  # Code generation
  build_runner: ^2.4.0
  freezed: ^2.5.0
  json_serializable: ^6.8.0
  riverpod_generator: ^3.0.0
  riverpod_lint: ^3.0.0

  # Testing
  mocktail: ^1.0.0

  # Linting
  flutter_lints: ^5.0.0

flutter:
  uses-material-design: true

  assets:
    - assets/lottie/
    - assets/images/
```

Then run:
```bash
cd apps/mobile && flutter pub get
```
</action>
<acceptance_criteria>
- `grep "flutter_riverpod" apps/mobile/pubspec.yaml` confirms Riverpod dependency
- `grep "go_router" apps/mobile/pubspec.yaml` confirms go_router dependency
- `grep "lottie" apps/mobile/pubspec.yaml` confirms Lottie dependency
- `grep "dio" apps/mobile/pubspec.yaml` confirms dio dependency
- `grep "freezed_annotation" apps/mobile/pubspec.yaml` confirms freezed dependency
- `grep "flutter_secure_storage" apps/mobile/pubspec.yaml` confirms secure storage
- `grep "kakao_flutter_sdk" apps/mobile/pubspec.yaml` confirms Kakao SDK
- `grep "build_runner" apps/mobile/pubspec.yaml` confirms build_runner dev dependency
- `cd apps/mobile && flutter pub get` exits with code 0
</acceptance_criteria>
</task>

<task id="04.3">
<title>Create feature-first directory structure and asset directories</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/apps/mobile/lib/ (current state)
- /Users/ahnchul0/Downloads/saju/.planning/research/ARCHITECTURE.md (Flutter project structure)
</read_first>
<action>
Create the directory structure inside `apps/mobile/`:

```bash
mkdir -p apps/mobile/lib/core/theme
mkdir -p apps/mobile/lib/core/constants
mkdir -p apps/mobile/lib/core/router
mkdir -p apps/mobile/lib/features/auth
mkdir -p apps/mobile/lib/features/saju
mkdir -p apps/mobile/lib/features/compatibility
mkdir -p apps/mobile/lib/features/daily_fortune
mkdir -p apps/mobile/lib/features/monthly
mkdir -p apps/mobile/lib/features/consultation
mkdir -p apps/mobile/lib/features/onboarding
mkdir -p apps/mobile/lib/features/subscription
mkdir -p apps/mobile/lib/shared/widgets
mkdir -p apps/mobile/lib/data/repositories
mkdir -p apps/mobile/lib/data/models
mkdir -p apps/mobile/lib/data/api
mkdir -p apps/mobile/assets/lottie
mkdir -p apps/mobile/assets/images
```

Place `.gitkeep` files in each leaf feature directory and asset directories.
</action>
<acceptance_criteria>
- `test -d apps/mobile/lib/core/theme && echo "exists"` outputs "exists"
- `test -d apps/mobile/lib/core/constants && echo "exists"` outputs "exists"
- `test -d apps/mobile/lib/core/router && echo "exists"` outputs "exists"
- `test -d apps/mobile/lib/features/auth && echo "exists"` outputs "exists"
- `test -d apps/mobile/lib/features/saju && echo "exists"` outputs "exists"
- `test -d apps/mobile/lib/shared/widgets && echo "exists"` outputs "exists"
- `test -d apps/mobile/lib/data/repositories && echo "exists"` outputs "exists"
- `test -d apps/mobile/lib/data/models && echo "exists"` outputs "exists"
- `test -d apps/mobile/lib/data/api && echo "exists"` outputs "exists"
- `test -d apps/mobile/assets/lottie && echo "exists"` outputs "exists"
- `test -d apps/mobile/assets/images && echo "exists"` outputs "exists"
</acceptance_criteria>
</task>

<task id="04.4">
<title>Create core theme, constants, router, and main.dart</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/apps/mobile/lib/main.dart (current state from flutter create)
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 5: Phase 1 Contents)
</read_first>
<action>
Create `apps/mobile/lib/core/theme/app_theme.dart`:

```dart
import 'package:flutter/material.dart';

class AppTheme {
  AppTheme._();

  // Primary colors - 사주 app dark/mystical theme
  static const Color primaryColor = Color(0xFF6B3FA0);
  static const Color primaryLight = Color(0xFF9C6FD4);
  static const Color primaryDark = Color(0xFF3D1F6E);
  static const Color accentColor = Color(0xFFFFB74D);
  static const Color backgroundColor = Color(0xFF1A1A2E);
  static const Color surfaceColor = Color(0xFF16213E);
  static const Color errorColor = Color(0xFFCF6679);

  // Text colors
  static const Color textPrimary = Color(0xFFE0E0E0);
  static const Color textSecondary = Color(0xFFB0B0B0);

  static ThemeData get darkTheme {
    return ThemeData(
      useMaterial3: true,
      brightness: Brightness.dark,
      colorScheme: const ColorScheme.dark(
        primary: primaryColor,
        secondary: accentColor,
        surface: surfaceColor,
        error: errorColor,
      ),
      scaffoldBackgroundColor: backgroundColor,
      appBarTheme: const AppBarTheme(
        backgroundColor: surfaceColor,
        foregroundColor: textPrimary,
        elevation: 0,
      ),
      textTheme: const TextTheme(
        headlineLarge: TextStyle(
          fontSize: 28,
          fontWeight: FontWeight.bold,
          color: textPrimary,
        ),
        headlineMedium: TextStyle(
          fontSize: 22,
          fontWeight: FontWeight.w600,
          color: textPrimary,
        ),
        bodyLarge: TextStyle(
          fontSize: 16,
          color: textPrimary,
        ),
        bodyMedium: TextStyle(
          fontSize: 14,
          color: textSecondary,
        ),
      ),
    );
  }
}
```

Create `apps/mobile/lib/core/constants/app_constants.dart`:

```dart
class AppConstants {
  AppConstants._();

  static const String appName = '사주천명';
  static const String appVersion = '0.1.0';

  // API endpoints
  static const String defaultGatewayUrl = 'http://localhost:3000';

  // Subscription tiers
  static const String tierFree = 'free';
  static const String tierPerReading = 'per_reading';
  static const String tierStandard = 'standard';
  static const String tierPremium = 'premium';
}
```

Create `apps/mobile/lib/core/router/app_router.dart`:

```dart
import 'package:go_router/go_router.dart';
import 'package:flutter/material.dart';

final GoRouter appRouter = GoRouter(
  initialLocation: '/',
  routes: [
    GoRoute(
      path: '/',
      name: 'home',
      builder: (context, state) => const Scaffold(
        body: Center(
          child: Text('사주천명 - Home'),
        ),
      ),
    ),
  ],
);
```

Replace `apps/mobile/lib/main.dart`:

```dart
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'core/theme/app_theme.dart';
import 'core/router/app_router.dart';
import 'core/constants/app_constants.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  runApp(
    const ProviderScope(
      child: SajuApp(),
    ),
  );
}

class SajuApp extends StatelessWidget {
  const SajuApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp.router(
      title: AppConstants.appName,
      theme: AppTheme.darkTheme,
      routerConfig: appRouter,
      debugShowCheckedModeBanner: false,
    );
  }
}
```
</action>
<acceptance_criteria>
- `test -f apps/mobile/lib/core/theme/app_theme.dart && echo "exists"` outputs "exists"
- `test -f apps/mobile/lib/core/constants/app_constants.dart && echo "exists"` outputs "exists"
- `test -f apps/mobile/lib/core/router/app_router.dart && echo "exists"` outputs "exists"
- `grep "AppTheme" apps/mobile/lib/core/theme/app_theme.dart` confirms theme class
- `grep "사주천명" apps/mobile/lib/core/constants/app_constants.dart` confirms app name
- `grep "GoRouter" apps/mobile/lib/core/router/app_router.dart` confirms router
- `grep "ProviderScope" apps/mobile/lib/main.dart` confirms Riverpod setup
- `grep "MaterialApp.router" apps/mobile/lib/main.dart` confirms router integration
- `grep "AppTheme.darkTheme" apps/mobile/lib/main.dart` confirms theme usage
</acceptance_criteria>
</task>

<task id="04.5">
<title>Create analysis_options.yaml with strict rules</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/apps/mobile/analysis_options.yaml (current state from flutter create)
</read_first>
<action>
Replace `apps/mobile/analysis_options.yaml`:

```yaml
include: package:flutter_lints/flutter.yaml

analyzer:
  errors:
    missing_return: error
    missing_required_param: error
    dead_code: warning
  language:
    strict-casts: true
    strict-inference: true
    strict-raw-types: true
  exclude:
    - "**/*.g.dart"
    - "**/*.freezed.dart"

linter:
  rules:
    - always_declare_return_types
    - avoid_empty_else
    - avoid_print
    - avoid_relative_lib_imports
    - avoid_returning_null_for_future
    - cancel_subscriptions
    - close_sinks
    - prefer_const_constructors
    - prefer_const_declarations
    - prefer_final_fields
    - prefer_final_locals
    - prefer_single_quotes
    - require_trailing_commas
    - sort_constructors_first
    - unawaited_futures
    - unnecessary_await_in_return
    - use_key_in_widget_constructors
```
</action>
<acceptance_criteria>
- `test -f apps/mobile/analysis_options.yaml && echo "exists"` outputs "exists"
- `grep "strict-casts: true" apps/mobile/analysis_options.yaml` confirms strict casts
- `grep "strict-inference: true" apps/mobile/analysis_options.yaml` confirms strict inference
- `grep "prefer_const_constructors" apps/mobile/analysis_options.yaml` confirms lint rule
- `grep '"\*\*/\*.g.dart"' apps/mobile/analysis_options.yaml` confirms generated file exclusion
</acceptance_criteria>
</task>

<task id="04.6">
<title>Create basic widget test</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/apps/mobile/lib/main.dart (verify app widget name)
</read_first>
<action>
Replace `apps/mobile/test/widget_test.dart`:

```dart
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:saju_app/main.dart';

void main() {
  testWidgets('App renders without error', (WidgetTester tester) async {
    await tester.pumpWidget(
      const ProviderScope(
        child: SajuApp(),
      ),
    );

    // Verify the app renders
    expect(find.byType(MaterialApp), findsOneWidget);
  });

  testWidgets('Home screen shows app title', (WidgetTester tester) async {
    await tester.pumpWidget(
      const ProviderScope(
        child: SajuApp(),
      ),
    );

    // Verify home screen content
    expect(find.text('사주천명 - Home'), findsOneWidget);
  });
}
```
</action>
<acceptance_criteria>
- `test -f apps/mobile/test/widget_test.dart && echo "exists"` outputs "exists"
- `grep "SajuApp" apps/mobile/test/widget_test.dart` confirms app widget reference
- `grep "ProviderScope" apps/mobile/test/widget_test.dart` confirms Riverpod test setup
- `grep "사주천명" apps/mobile/test/widget_test.dart` confirms content test
</acceptance_criteria>
</task>

<task id="04.7">
<title>Verify Flutter project builds, analyzes, and tests pass</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/apps/mobile/pubspec.yaml (verify project config)
</read_first>
<action>
Run the following from `apps/mobile/`:

```bash
cd apps/mobile
flutter pub get
dart analyze --fatal-infos
flutter test
flutter build apk --debug
```

All commands must exit with code 0. Fix any analysis warnings, test failures, or build errors before completing.

Note: `flutter build apk --debug` is sufficient for CI verification on Ubuntu. iOS build verification (`flutter build ios`) requires macOS with Xcode and will be verified separately.
</action>
<acceptance_criteria>
- `cd apps/mobile && dart analyze --fatal-infos` exits with code 0
- `cd apps/mobile && flutter test` exits with code 0 and reports 2 tests passing
- `cd apps/mobile && flutter build apk --debug` exits with code 0
</acceptance_criteria>
</task>

## Verification

After all tasks complete:
1. `cd apps/mobile && flutter build apk --debug` succeeds
2. `cd apps/mobile && flutter test` passes all widget tests
3. `cd apps/mobile && dart analyze --fatal-infos` passes clean
4. Feature-first directory structure is in place

---
*Plan: 04-flutter-project*
*Phase: 01-project-infrastructure-database*
*Wave: 2*
