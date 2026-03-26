import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:saju_app/features/auth/application/auth_notifier.dart';
import 'package:saju_app/features/auth/data/auth_api_client.dart';
import 'package:saju_app/features/auth/data/auth_repository.dart';
import 'package:saju_app/features/auth/data/social_auth_service.dart';
import 'package:saju_app/features/auth/data/token_storage.dart';
import 'package:saju_app/features/auth/domain/auth_state.dart';
import 'package:saju_app/features/auth/domain/user_model.dart';
import 'package:saju_app/features/auth/presentation/login_screen.dart';

// Mocks
class MockAuthRepository extends Mock implements AuthRepository {}

class MockTokenStorage extends Mock implements TokenStorage {}

class MockSocialAuthService extends Mock implements SocialAuthService {}

class MockAuthApiClient extends Mock implements AuthApiClient {}

void main() {
  late MockAuthRepository mockRepo;
  late MockTokenStorage mockTokenStorage;

  setUp(() {
    mockRepo = MockAuthRepository();
    mockTokenStorage = MockTokenStorage();
  });

  /// Build a testable widget tree with overridden providers.
  Widget buildTestWidget() {
    return ProviderScope(
      overrides: [
        authRepositoryProvider.overrideWithValue(mockRepo),
        tokenStorageProvider.overrideWithValue(mockTokenStorage),
      ],
      child: MaterialApp(
        home: const LoginScreen(),
      ),
    );
  }

  group('LoginScreen', () {
    testWidgets('renders 4 social login buttons', (tester) async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.unauthenticated);

      await tester.pumpWidget(buildTestWidget());
      await tester.pumpAndSettle();

      // Verify all 4 provider buttons are present
      expect(find.text('카카오로 시작하기'), findsOneWidget);
      expect(find.text('네이버로 시작하기'), findsOneWidget);
      expect(find.text('Apple로 시작하기'), findsOneWidget);
      expect(find.text('Google로 시작하기'), findsOneWidget);
    });

    testWidgets('all buttons are visible and enabled', (tester) async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.unauthenticated);

      await tester.pumpWidget(buildTestWidget());
      await tester.pumpAndSettle();

      // Find all OutlinedButton widgets (the social login button type)
      final buttons = find.byType(OutlinedButton);
      expect(buttons, findsNWidgets(4));

      // All should be enabled (onPressed is not null)
      for (int i = 0; i < 4; i++) {
        final button = tester.widget<OutlinedButton>(buttons.at(i));
        expect(button.onPressed, isNotNull, reason: 'Button $i should be enabled');
      }
    });

    testWidgets('tapping Kakao button triggers login flow', (tester) async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.unauthenticated);
      when(() => mockRepo.login(SocialProvider.kakao))
          .thenAnswer((_) async => const UserModel(
                id: 'test-id',
                provider: SocialProvider.kakao,
              ));

      await tester.pumpWidget(buildTestWidget());
      await tester.pumpAndSettle();

      // Tap the Kakao button
      await tester.tap(find.text('카카오로 시작하기'));
      await tester.pump();

      // Verify login was called with kakao provider
      verify(() => mockRepo.login(SocialProvider.kakao)).called(1);
    });

    testWidgets('app title is displayed', (tester) async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.unauthenticated);

      await tester.pumpWidget(buildTestWidget());
      await tester.pumpAndSettle();

      expect(find.text('사주천명'), findsOneWidget);
      expect(find.text('AI 기반 사주 분석'), findsOneWidget);
    });

    testWidgets('terms notice is displayed', (tester) async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.unauthenticated);

      await tester.pumpWidget(buildTestWidget());
      await tester.pumpAndSettle();

      expect(
        find.textContaining('서비스 이용약관'),
        findsOneWidget,
      );
    });
  });
}
