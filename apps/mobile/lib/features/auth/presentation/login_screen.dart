import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:fluttertoast/fluttertoast.dart';

import '../application/auth_notifier.dart';
import '../domain/auth_state.dart';
import '../domain/user_model.dart';
import 'widgets/social_login_button.dart';

/// Login screen with 4 social login buttons (D-01).
///
/// Design:
/// - App logo/title at top
/// - 4 social login buttons stacked vertically with equal spacing
/// - Loading state disables all buttons while any login is in progress
/// - Error handling shows bottom toast message on failure (D-03)
class LoginScreen extends ConsumerStatefulWidget {
  const LoginScreen({super.key});

  @override
  ConsumerState<LoginScreen> createState() => _LoginScreenState();
}

class _LoginScreenState extends ConsumerState<LoginScreen> {
  SocialProvider? _loadingProvider;

  @override
  Widget build(BuildContext context) {
    final authState = ref.watch(authProvider);

    // Listen for error messages and show toast (D-03)
    ref.listen<AsyncValue<AuthState>>(authProvider, (previous, next) {
      next.whenData((state) {
        if (state.errorMessage != null) {
          Fluttertoast.showToast(
            msg: state.errorMessage!,
            toastLength: Toast.LENGTH_LONG,
            gravity: ToastGravity.BOTTOM,
            backgroundColor: const Color(0xFFCF6679),
            textColor: Colors.white,
            fontSize: 14,
          );
        }
      });

      // Reset loading state when auth completes
      if (!next.isLoading) {
        setState(() {
          _loadingProvider = null;
        });
      }
    });

    final isLoading = authState.isLoading || _loadingProvider != null;

    return Scaffold(
      body: SafeArea(
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 32),
          child: Column(
            children: [
              const Spacer(flex: 3),

              // App logo/title
              const Icon(
                Icons.auto_awesome,
                size: 64,
                color: Color(0xFF6B3FA0),
              ),
              const SizedBox(height: 16),
              Text(
                '사주천명',
                style: Theme.of(context).textTheme.headlineLarge?.copyWith(
                      fontWeight: FontWeight.bold,
                      color: const Color(0xFFE0E0E0),
                    ),
              ),
              const SizedBox(height: 8),
              Text(
                'AI 기반 사주 분석',
                style: Theme.of(context).textTheme.bodyLarge?.copyWith(
                      color: const Color(0xFFB0B0B0),
                    ),
              ),

              const Spacer(flex: 2),

              // Social login buttons (D-01: 4 buttons equal size)
              SocialLoginButton(
                provider: SocialProvider.kakao,
                isLoading: _loadingProvider == SocialProvider.kakao,
                onPressed: isLoading
                    ? null
                    : () => _handleLogin(SocialProvider.kakao),
              ),
              const SizedBox(height: 12),
              SocialLoginButton(
                provider: SocialProvider.naver,
                isLoading: _loadingProvider == SocialProvider.naver,
                onPressed: isLoading
                    ? null
                    : () => _handleLogin(SocialProvider.naver),
              ),
              const SizedBox(height: 12),
              SocialLoginButton(
                provider: SocialProvider.apple,
                isLoading: _loadingProvider == SocialProvider.apple,
                onPressed: isLoading
                    ? null
                    : () => _handleLogin(SocialProvider.apple),
              ),
              const SizedBox(height: 12),
              SocialLoginButton(
                provider: SocialProvider.google,
                isLoading: _loadingProvider == SocialProvider.google,
                onPressed: isLoading
                    ? null
                    : () => _handleLogin(SocialProvider.google),
              ),

              const Spacer(flex: 1),

              // Terms notice
              Text(
                '시작하면 서비스 이용약관 및 개인정보처리방침에 동의하게 됩니다',
                textAlign: TextAlign.center,
                style: Theme.of(context).textTheme.bodySmall?.copyWith(
                      color: const Color(0xFF808080),
                      fontSize: 11,
                    ),
              ),
              const SizedBox(height: 24),
            ],
          ),
        ),
      ),
    );
  }

  void _handleLogin(SocialProvider provider) {
    setState(() {
      _loadingProvider = provider;
    });
    ref.read(authProvider.notifier).login(provider);
  }
}
