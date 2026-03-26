import '../domain/auth_state.dart';
import '../domain/user_model.dart';
import 'auth_api_client.dart';
import 'social_auth_service.dart';
import 'token_storage.dart';

/// Repository that orchestrates social auth, API client, and token storage.
///
/// This is the single entry point for all authentication operations.
/// It coordinates between:
/// - [SocialAuthService] for native SDK login
/// - [AuthApiClient] for Gateway API calls
/// - [TokenStorage] for secure token persistence
class AuthRepository {
  final SocialAuthService _socialAuthService;
  final AuthApiClient _authApiClient;
  final TokenStorage _tokenStorage;

  // Cache the current user in memory for quick access
  UserModel? _currentUser;

  AuthRepository({
    required SocialAuthService socialAuthService,
    required AuthApiClient authApiClient,
    required TokenStorage tokenStorage,
  })  : _socialAuthService = socialAuthService,
        _authApiClient = authApiClient,
        _tokenStorage = tokenStorage;

  /// Get the cached current user.
  UserModel? get currentUser => _currentUser;

  /// Full login flow:
  /// 1. Get social token from native SDK
  /// 2. Send to Gateway /auth/login
  /// 3. Store tokens securely
  /// 4. Return user model
  Future<UserModel> login(SocialProvider provider) async {
    // Step 1: Social SDK login
    final socialToken =
        await _socialAuthService.loginWithProvider(provider);

    // Step 2: Get device ID
    final deviceId = await _tokenStorage.getOrCreateDeviceId();

    // Step 3: Exchange social token for app tokens
    final response = await _authApiClient.login(
      provider: provider.name,
      socialToken: socialToken,
      deviceId: deviceId,
    );

    // Step 4: Store tokens securely
    await _tokenStorage.saveTokens(
      accessToken: response.accessToken,
      refreshToken: response.refreshToken,
    );

    // Step 5: Cache user
    _currentUser = response.user;
    return response.user;
  }

  /// Refresh session using stored refresh token.
  ///
  /// Returns the updated user or null if refresh fails.
  Future<UserModel?> refreshSession() async {
    final refreshToken = await _tokenStorage.getRefreshToken();
    if (refreshToken == null) {
      return null;
    }

    try {
      final response = await _authApiClient.refresh(
        refreshToken: refreshToken,
      );

      await _tokenStorage.saveTokens(
        accessToken: response.accessToken,
        refreshToken: response.refreshToken,
      );

      // Fetch full user profile after refresh
      final user = response.user ?? await _authApiClient.getMe();
      _currentUser = user;
      return user;
    } catch (_) {
      // Refresh failed (expired, revoked, etc.)
      await clearSession();
      return null;
    }
  }

  /// Logout: invalidate server session and clear local tokens.
  Future<void> logout() async {
    try {
      await _authApiClient.logout();
    } catch (_) {
      // Ignore server logout errors; always clear local state
    } finally {
      await clearSession();
    }
  }

  /// Update user birth profile.
  Future<UserModel> updateProfile(Map<String, dynamic> data) async {
    final user = await _authApiClient.updateProfile(data);
    _currentUser = user;
    return user;
  }

  /// Check authentication status on app startup.
  ///
  /// Reads stored tokens and attempts a refresh:
  /// - If refresh succeeds and user has profile -> authenticated
  /// - If refresh succeeds but no profile -> needsProfile
  /// - If no stored tokens or refresh fails -> unauthenticated
  Future<AuthStatus> checkAuthStatus() async {
    final refreshToken = await _tokenStorage.getRefreshToken();
    if (refreshToken == null) {
      return AuthStatus.unauthenticated;
    }

    final user = await refreshSession();
    if (user == null) {
      return AuthStatus.unauthenticated;
    }

    return user.hasProfile
        ? AuthStatus.authenticated
        : AuthStatus.needsProfile;
  }

  /// Clear local session state (tokens + cached user).
  Future<void> clearSession() async {
    await _tokenStorage.clearTokens();
    _currentUser = null;
  }
}
