import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../features/auth/application/auth_notifier.dart';
import '../../features/auth/data/auth_api_client.dart';
import '../../features/auth/data/token_storage.dart';
import '../constants/app_constants.dart';
import 'auth_interceptor.dart';

/// Creates a configured Dio instance for API communication.
///
/// Features:
/// - Base URL from environment config (API Gateway URL)
/// - AuthInterceptor for automatic token injection and refresh
/// - Logging interceptor in debug mode
/// - Connection timeout: 10s, receive timeout: 30s
Dio createDio({
  required TokenStorage tokenStorage,
  String? baseUrl,
  VoidCallback? onLogout,
}) {
  final dio = Dio(
    BaseOptions(
      baseUrl: baseUrl ?? AppConstants.defaultGatewayUrl,
      connectTimeout: const Duration(seconds: 10),
      receiveTimeout: const Duration(seconds: 30),
      headers: {
        'Content-Type': 'application/json',
        'Accept': 'application/json',
      },
    ),
  );

  // Add auth interceptor for automatic token injection and 401 refresh
  dio.interceptors.add(
    AuthInterceptor(
      tokenStorage: tokenStorage,
      dio: dio,
      onLogout: onLogout,
    ),
  );

  // Add PII-safe logging interceptor in debug mode.
  // birth_date and birth_time values are redacted from request/response logs.
  if (kDebugMode) {
    dio.interceptors.add(
      LogInterceptor(
        requestBody: true,
        responseBody: true,
        error: true,
        logPrint: (obj) {
          final text = obj.toString();
          // Redact PII fields: birth_date and birth_time values
          final redacted = text
              .replaceAll(
                RegExp(r'"birth_date"\s*:\s*"[^"]*"'),
                '"birth_date": "[REDACTED]"',
              )
              .replaceAll(
                RegExp(r'"birth_time"\s*:\s*"[^"]*"'),
                '"birth_time": "[REDACTED]"',
              )
              .replaceAll(
                RegExp(r'birth_date=[^&\s,}]*'),
                'birth_date=[REDACTED]',
              )
              .replaceAll(
                RegExp(r'birth_time=[^&\s,}]*'),
                'birth_time=[REDACTED]',
              );
          debugPrint(redacted);
        },
      ),
    );
  }

  return dio;
}

/// Riverpod provider for the main Dio instance (with auth interceptor).
final dioProvider = Provider<Dio>((ref) {
  final tokenStorage = ref.watch(tokenStorageProvider);

  return createDio(
    tokenStorage: tokenStorage,
    onLogout: () {
      // Trigger logout through auth notifier when refresh fails
      ref.read(authProvider.notifier).logout();
    },
  );
});

/// Riverpod provider for a plain Dio instance (without auth interceptor).
/// Used for auth endpoints that don't need Bearer token.
final plainDioProvider = Provider<Dio>((ref) {
  return Dio(
    BaseOptions(
      baseUrl: AppConstants.defaultGatewayUrl,
      connectTimeout: const Duration(seconds: 10),
      receiveTimeout: const Duration(seconds: 30),
      headers: {
        'Content-Type': 'application/json',
        'Accept': 'application/json',
      },
    ),
  );
});

/// Override for authApiClientProvider with actual Dio instance.
final authApiClientOverrideProvider = Provider<AuthApiClient>((ref) {
  final dio = ref.watch(plainDioProvider);
  return AuthApiClient(dio: dio);
});
