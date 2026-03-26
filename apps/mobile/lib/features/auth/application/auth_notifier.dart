import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../data/auth_api_client.dart';
import '../data/auth_repository.dart';
import '../data/social_auth_service.dart';
import '../data/token_storage.dart';
import '../domain/auth_state.dart';
import '../domain/user_model.dart';

/// Riverpod provider for [TokenStorage].
final tokenStorageProvider = Provider<TokenStorage>(
  (ref) => TokenStorage(),
);

/// Riverpod provider for [SocialAuthService].
final socialAuthServiceProvider = Provider<SocialAuthService>(
  (ref) => SocialAuthService(),
);

/// Riverpod provider for [AuthApiClient].
///
/// Uses a plain Dio instance (without AuthInterceptor) since auth
/// endpoints don't require Bearer token authentication.
/// The actual Dio instance is provided by the dioProvider in core/network.
final authApiClientProvider = Provider<AuthApiClient>(
  (ref) => throw UnimplementedError(
    'authApiClientProvider must be overridden with a Dio instance',
  ),
);

/// Riverpod provider for [AuthRepository].
final authRepositoryProvider = Provider<AuthRepository>(
  (ref) => AuthRepository(
    socialAuthService: ref.watch(socialAuthServiceProvider),
    authApiClient: ref.watch(authApiClientProvider),
    tokenStorage: ref.watch(tokenStorageProvider),
  ),
);

/// Auth state notifier that manages authentication flow via Riverpod.
///
/// Provides:
/// - [build]: checks stored tokens on startup (auto-login)
/// - [login]: social provider login with state transitions
/// - [saveProfile]: update birth profile and transition to authenticated
/// - [logout]: clear session and transition to unauthenticated
class AuthNotifier extends AsyncNotifier<AuthState> {
  late AuthRepository _repository;

  @override
  Future<AuthState> build() async {
    _repository = ref.watch(authRepositoryProvider);

    try {
      final status = await _repository.checkAuthStatus();
      return AuthState(status: status);
    } catch (e) {
      debugPrint('Auth check failed: $e');
      return const AuthState.unauthenticated();
    }
  }

  /// Login with the specified social provider.
  ///
  /// State transitions:
  /// - On success with profile: -> authenticated
  /// - On success without profile: -> needsProfile (new user, D-02)
  /// - On error: keeps current state, sets errorMessage
  Future<void> login(SocialProvider provider) async {
    state = const AsyncValue.loading();

    try {
      final user = await _repository.login(provider);

      if (user.hasProfile) {
        state = const AsyncValue.data(AuthState.authenticated());
      } else {
        state = const AsyncValue.data(AuthState.needsProfile());
      }
    } catch (e, st) {
      state = AsyncValue.data(
        AuthState(
          status: AuthStatus.unauthenticated,
          errorMessage: _getErrorMessage(e),
        ),
      );
      debugPrint('Login failed: $e\n$st');
    }
  }

  /// Save birth profile and transition to authenticated.
  ///
  /// Called from BirthInputScreen after user enters birth datetime.
  Future<void> saveProfile(Map<String, dynamic> data) async {
    state = const AsyncValue.loading();

    try {
      await _repository.updateProfile(data);
      state = const AsyncValue.data(AuthState.authenticated());
    } catch (e, st) {
      state = AsyncValue.data(
        AuthState(
          status: AuthStatus.needsProfile,
          errorMessage: _getErrorMessage(e),
        ),
      );
      debugPrint('Profile save failed: $e\n$st');
    }
  }

  /// Logout and clear all session data.
  Future<void> logout() async {
    state = const AsyncValue.loading();
    await _repository.logout();
    state = const AsyncValue.data(AuthState.unauthenticated());
  }

  /// Extract a user-friendly Korean error message from exceptions.
  String _getErrorMessage(Object error) {
    final message = error.toString();

    if (message.contains('cancelled') || message.contains('cancel')) {
      return '로그인이 취소되었습니다';
    }
    if (message.contains('network') || message.contains('SocketException')) {
      return '네트워크 연결을 확인해주세요';
    }
    return '로그인에 실패했습니다. 다시 시도해주세요';
  }
}

/// The main auth provider used across the app.
///
/// Usage:
/// ```dart
/// final authState = ref.watch(authProvider);
/// ref.read(authProvider.notifier).login(SocialProvider.kakao);
/// ```
final authProvider = AsyncNotifierProvider<AuthNotifier, AuthState>(
  () => AuthNotifier(),
);
