import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:saju_app/features/auth/application/auth_notifier.dart';
import 'package:saju_app/features/auth/data/auth_repository.dart';
import 'package:saju_app/features/auth/domain/auth_state.dart';
import 'package:saju_app/features/auth/domain/user_model.dart';

// Mocks
class MockAuthRepository extends Mock implements AuthRepository {}

void main() {
  late MockAuthRepository mockRepo;
  late ProviderContainer container;

  setUp(() {
    mockRepo = MockAuthRepository();

    container = ProviderContainer(
      overrides: [
        authRepositoryProvider.overrideWithValue(mockRepo),
      ],
    );
  });

  tearDown(() {
    container.dispose();
  });

  /// Helper: create a user model with or without a profile.
  UserModel _userWithProfile() => const UserModel(
        id: 'test-user-id',
        provider: SocialProvider.kakao,
        nickname: 'TestUser',
        birthDate: '1990-05-15',
        birthTime: '14:00',
        birthType: BirthType.solar,
      );

  UserModel _userWithoutProfile() => const UserModel(
        id: 'test-new-user-id',
        provider: SocialProvider.kakao,
        nickname: 'NewUser',
      );

  group('AuthNotifier', () {
    test('initial state is AuthStatus.initial', () {
      // Before any auth check completes, state should be initial
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.unauthenticated);

      final notifier = container.read(authProvider.notifier);
      // The provider is async, so the initial value is AsyncLoading
      final state = container.read(authProvider);
      expect(state.isLoading || state.valueOrNull?.status == AuthStatus.initial,
          isTrue);
    });

    test('successful login with existing user -> authenticated', () async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.unauthenticated);
      when(() => mockRepo.login(SocialProvider.kakao))
          .thenAnswer((_) async => _userWithProfile());

      // Wait for build to complete
      await container.read(authProvider.future);

      // Perform login
      await container.read(authProvider.notifier).login(SocialProvider.kakao);

      final state = container.read(authProvider);
      expect(state.valueOrNull?.status, AuthStatus.authenticated);
    });

    test('successful login with new user (no profile) -> needsProfile',
        () async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.unauthenticated);
      when(() => mockRepo.login(SocialProvider.kakao))
          .thenAnswer((_) async => _userWithoutProfile());

      await container.read(authProvider.future);

      await container.read(authProvider.notifier).login(SocialProvider.kakao);

      final state = container.read(authProvider);
      expect(state.valueOrNull?.status, AuthStatus.needsProfile);
    });

    test('login failure -> unauthenticated with error', () async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.unauthenticated);
      when(() => mockRepo.login(SocialProvider.kakao))
          .thenThrow(Exception('network error'));

      await container.read(authProvider.future);

      await container.read(authProvider.notifier).login(SocialProvider.kakao);

      final state = container.read(authProvider);
      expect(state.valueOrNull?.status, AuthStatus.unauthenticated);
      expect(state.valueOrNull?.errorMessage, isNotNull);
    });

    test('successful profile save -> authenticated', () async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.needsProfile);
      when(() => mockRepo.updateProfile(any()))
          .thenAnswer((_) async => _userWithProfile());

      await container.read(authProvider.future);

      await container
          .read(authProvider.notifier)
          .saveProfile({'birth_date': '1990-05-15'});

      final state = container.read(authProvider);
      expect(state.valueOrNull?.status, AuthStatus.authenticated);
    });

    test('logout -> unauthenticated', () async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.authenticated);
      when(() => mockRepo.logout()).thenAnswer((_) async {});

      await container.read(authProvider.future);

      await container.read(authProvider.notifier).logout();

      final state = container.read(authProvider);
      expect(state.valueOrNull?.status, AuthStatus.unauthenticated);
    });

    test('auto-login with valid refresh token -> authenticated', () async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.authenticated);

      final state = await container.read(authProvider.future);
      expect(state.status, AuthStatus.authenticated);
    });

    test('auto-login with expired refresh token -> unauthenticated', () async {
      when(() => mockRepo.checkAuthStatus())
          .thenAnswer((_) async => AuthStatus.unauthenticated);

      final state = await container.read(authProvider.future);
      expect(state.status, AuthStatus.unauthenticated);
    });
  });
}
