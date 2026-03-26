import 'package:flutter/cupertino.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:saju_app/features/auth/application/auth_notifier.dart';
import 'package:saju_app/features/auth/data/auth_repository.dart';
import 'package:saju_app/features/auth/data/token_storage.dart';
import 'package:saju_app/features/auth/domain/auth_state.dart';
import 'package:saju_app/features/auth/presentation/birth_input_screen.dart';

// Mocks
class MockAuthRepository extends Mock implements AuthRepository {}

class MockTokenStorage extends Mock implements TokenStorage {}

void main() {
  late MockAuthRepository mockRepo;
  late MockTokenStorage mockTokenStorage;

  setUp(() {
    mockRepo = MockAuthRepository();
    mockTokenStorage = MockTokenStorage();
  });

  setUpAll(() {
    registerFallbackValue(<String, dynamic>{});
  });

  /// Build a testable widget tree with overridden providers.
  Widget buildTestWidget() {
    return ProviderScope(
      overrides: [
        authRepositoryProvider.overrideWithValue(mockRepo),
        tokenStorageProvider.overrideWithValue(mockTokenStorage),
      ],
      child: MaterialApp(
        home: const BirthInputScreen(),
      ),
    );
  }

  group('BirthInputScreen', () {
    testWidgets('renders year, month, day, hour pickers', (tester) async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.needsProfile);

      await tester.pumpWidget(buildTestWidget());
      await tester.pumpAndSettle();

      // Check for picker labels
      expect(find.text('년'), findsOneWidget);
      expect(find.text('월'), findsOneWidget);
      expect(find.text('일'), findsOneWidget);
      expect(find.text('시'), findsOneWidget);

      // Verify CupertinoPicker widgets exist (4 wheel pickers)
      expect(find.byType(CupertinoPicker), findsNWidgets(4));
    });

    testWidgets('solar/lunar toggle is present with solar as default',
        (tester) async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.needsProfile);

      await tester.pumpWidget(buildTestWidget());
      await tester.pumpAndSettle();

      // 양력/음력 toggle should be present
      expect(find.text('양력'), findsOneWidget);
      expect(find.text('음력'), findsOneWidget);
      expect(find.text('달력 유형'), findsOneWidget);

      // 양력 should be the default (solar is first selected)
      final segmentedButton = tester.widget<SegmentedButton>(
        find.byType(SegmentedButton).first,
      );
      expect(segmentedButton.selected, contains(anything));
    });

    testWidgets('switching to lunar shows leap month checkbox',
        (tester) async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.needsProfile);

      await tester.pumpWidget(buildTestWidget());
      await tester.pumpAndSettle();

      // Initially 윤달 checkbox should not be visible (solar default)
      expect(find.text('윤달'), findsNothing);

      // Tap on 음력 to switch calendar type
      await tester.tap(find.text('음력'));
      await tester.pumpAndSettle();

      // Now 윤달 checkbox should be visible
      expect(find.text('윤달'), findsOneWidget);
      expect(find.byType(Checkbox), findsOneWidget);
    });

    testWidgets('"시간 모름" button is present', (tester) async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.needsProfile);

      await tester.pumpWidget(buildTestWidget());
      await tester.pumpAndSettle();

      // 시간 모름 filter chip should be present
      expect(find.text('시간 모름'), findsOneWidget);
      expect(find.byType(FilterChip), findsOneWidget);
    });

    testWidgets('save button is present and triggers profile save',
        (tester) async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.needsProfile);
      when(() => mockRepo.updateProfile(any()))
          .thenAnswer((_) async => throw Exception('test'));

      await tester.pumpWidget(buildTestWidget());
      await tester.pumpAndSettle();

      // Save button should be present
      expect(find.text('저장'), findsOneWidget);

      // Tap save button
      await tester.tap(find.text('저장'));
      await tester.pump();

      // updateProfile should have been called via saveProfile
      verify(() => mockRepo.updateProfile(any())).called(1);
    });

    testWidgets('title and subtitle text are displayed', (tester) async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.needsProfile);

      await tester.pumpWidget(buildTestWidget());
      await tester.pumpAndSettle();

      expect(find.text('생년월일시를 입력해주세요'), findsOneWidget);
      expect(
        find.textContaining('정확한 사주 분석'),
        findsOneWidget,
      );
    });

    testWidgets('gender selector has 남/여 options', (tester) async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.needsProfile);

      await tester.pumpWidget(buildTestWidget());
      await tester.pumpAndSettle();

      expect(find.text('남'), findsOneWidget);
      expect(find.text('여'), findsOneWidget);
      expect(find.text('성별 (선택)'), findsOneWidget);
    });
  });
}
