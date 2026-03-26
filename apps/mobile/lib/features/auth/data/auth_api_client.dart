import 'package:dio/dio.dart';

import '../domain/user_model.dart';

/// Response from the /auth/login endpoint.
class LoginResponse {
  final String accessToken;
  final String refreshToken;
  final bool isNew;
  final UserModel user;

  const LoginResponse({
    required this.accessToken,
    required this.refreshToken,
    required this.isNew,
    required this.user,
  });

  factory LoginResponse.fromJson(Map<String, dynamic> json) {
    return LoginResponse(
      accessToken: json['access_token'] as String,
      refreshToken: json['refresh_token'] as String,
      isNew: json['is_new'] as bool? ?? false,
      user: UserModel.fromJson(json['user'] as Map<String, dynamic>),
    );
  }
}

/// Response from the /auth/refresh endpoint.
class RefreshResponse {
  final String accessToken;
  final String refreshToken;
  final UserModel? user;

  const RefreshResponse({
    required this.accessToken,
    required this.refreshToken,
    this.user,
  });

  factory RefreshResponse.fromJson(Map<String, dynamic> json) {
    return RefreshResponse(
      accessToken: json['access_token'] as String,
      refreshToken: json['refresh_token'] as String,
      user: json['user'] != null
          ? UserModel.fromJson(json['user'] as Map<String, dynamic>)
          : null,
    );
  }
}

/// API client for authentication endpoints on the TS Gateway.
///
/// Uses a plain Dio instance (without AuthInterceptor) since auth endpoints
/// don't require Bearer token authentication.
class AuthApiClient {
  final Dio _dio;

  AuthApiClient({required Dio dio}) : _dio = dio;

  /// POST /auth/login - Exchange social token for app tokens.
  ///
  /// [provider] - Social provider name (kakao, naver, apple, google)
  /// [socialToken] - Token obtained from the social SDK
  /// [deviceId] - UUID v4 device identifier for session management
  Future<LoginResponse> login({
    required String provider,
    required String socialToken,
    required String deviceId,
  }) async {
    final response = await _dio.post(
      '/auth/login',
      data: {
        'provider': provider,
        'social_token': socialToken,
        'device_id': deviceId,
      },
    );

    return LoginResponse.fromJson(response.data as Map<String, dynamic>);
  }

  /// POST /auth/refresh - Refresh expired access token.
  ///
  /// [refreshToken] - The stored refresh token
  Future<RefreshResponse> refresh({
    required String refreshToken,
  }) async {
    final response = await _dio.post(
      '/auth/refresh',
      data: {
        'refresh_token': refreshToken,
      },
    );

    return RefreshResponse.fromJson(response.data as Map<String, dynamic>);
  }

  /// POST /auth/logout - Invalidate session on server side.
  Future<void> logout() async {
    await _dio.post('/auth/logout');
  }

  /// GET /users/me - Get current authenticated user profile.
  Future<UserModel> getMe() async {
    final response = await _dio.get('/users/me');
    return UserModel.fromJson(response.data as Map<String, dynamic>);
  }

  /// PUT /users/me/profile - Update user birth profile.
  ///
  /// [profileData] - Map containing birth_date, birth_time, birth_type,
  ///   is_leap_month, gender fields.
  Future<UserModel> updateProfile(Map<String, dynamic> profileData) async {
    final response = await _dio.put(
      '/users/me/profile',
      data: profileData,
    );
    return UserModel.fromJson(response.data as Map<String, dynamic>);
  }
}
