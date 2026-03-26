import 'package:flutter/material.dart';
import 'package:flutter_dotenv/flutter_dotenv.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:kakao_flutter_sdk/kakao_flutter_sdk.dart' as kakao;

import 'core/constants/app_constants.dart';
import 'core/network/dio_client.dart';
import 'core/router/app_router.dart';
import 'core/theme/app_theme.dart';
import 'features/auth/application/auth_notifier.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();

  // Load environment variables
  try {
    await dotenv.load(fileName: '.env');
  } catch (_) {
    // .env file may not exist in dev; use defaults
  }

  // Initialize Kakao SDK with native app key from env
  final kakaoAppKey = dotenv.env['KAKAO_NATIVE_APP_KEY'] ?? '';
  if (kakaoAppKey.isNotEmpty) {
    kakao.KakaoSdk.init(nativeAppKey: kakaoAppKey);
  }

  runApp(
    ProviderScope(
      overrides: [
        // Override authApiClientProvider with actual Dio-backed instance
        authApiClientProvider.overrideWithProvider(authApiClientOverrideProvider),
      ],
      child: const SajuApp(),
    ),
  );
}

/// Root app widget using ConsumerWidget to access Riverpod providers.
///
/// Uses routerProvider (go_router) for auth-aware navigation.
class SajuApp extends ConsumerWidget {
  const SajuApp({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final router = ref.watch(routerProvider);

    return MaterialApp.router(
      title: AppConstants.appName,
      theme: AppTheme.darkTheme,
      routerConfig: router,
      debugShowCheckedModeBanner: false,
    );
  }
}
