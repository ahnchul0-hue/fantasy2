import 'package:flutter/material.dart';

import '../../domain/user_model.dart';

/// Brand color and style configuration per social provider.
class _ProviderStyle {
  final Color backgroundColor;
  final Color textColor;
  final Color? borderColor;
  final IconData icon;
  final String label;

  const _ProviderStyle({
    required this.backgroundColor,
    required this.textColor,
    this.borderColor,
    required this.icon,
    required this.label,
  });
}

/// Reusable social login button with brand colors per provider.
///
/// Design requirements (D-01):
/// - 4 buttons equal size, full width with horizontal padding
/// - Kakao: #FEE500 bg, black text
/// - Naver: #03C75A bg, white text
/// - Apple: #000000 bg, white text
/// - Google: #FFFFFF bg, black text with gray border
class SocialLoginButton extends StatelessWidget {
  final SocialProvider provider;
  final VoidCallback? onPressed;
  final bool isLoading;

  const SocialLoginButton({
    super.key,
    required this.provider,
    required this.onPressed,
    this.isLoading = false,
  });

  static const Map<SocialProvider, _ProviderStyle> _styles = {
    SocialProvider.kakao: _ProviderStyle(
      backgroundColor: Color(0xFFFEE500),
      textColor: Color(0xFF191919),
      icon: Icons.chat_bubble,
      label: '카카오로 시작하기',
    ),
    SocialProvider.naver: _ProviderStyle(
      backgroundColor: Color(0xFF03C75A),
      textColor: Color(0xFFFFFFFF),
      icon: Icons.north_east,
      label: '네이버로 시작하기',
    ),
    SocialProvider.apple: _ProviderStyle(
      backgroundColor: Color(0xFF000000),
      textColor: Color(0xFFFFFFFF),
      icon: Icons.apple,
      label: 'Apple로 시작하기',
    ),
    SocialProvider.google: _ProviderStyle(
      backgroundColor: Color(0xFFFFFFFF),
      textColor: Color(0xFF191919),
      borderColor: Color(0xFFDDDDDD),
      icon: Icons.g_mobiledata,
      label: 'Google로 시작하기',
    ),
  };

  @override
  Widget build(BuildContext context) {
    final style = _styles[provider]!;

    return SizedBox(
      width: double.infinity,
      height: 52,
      child: OutlinedButton(
        onPressed: isLoading ? null : onPressed,
        style: OutlinedButton.styleFrom(
          backgroundColor: style.backgroundColor,
          foregroundColor: style.textColor,
          side: BorderSide(
            color: style.borderColor ?? style.backgroundColor,
            width: 1,
          ),
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(12),
          ),
          padding: const EdgeInsets.symmetric(horizontal: 16),
        ),
        child: isLoading
            ? SizedBox(
                width: 24,
                height: 24,
                child: CircularProgressIndicator(
                  strokeWidth: 2,
                  color: style.textColor,
                ),
              )
            : Row(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  Icon(style.icon, size: 22, color: style.textColor),
                  const SizedBox(width: 10),
                  Text(
                    style.label,
                    style: TextStyle(
                      fontSize: 16,
                      fontWeight: FontWeight.w600,
                      color: style.textColor,
                    ),
                  ),
                ],
              ),
      ),
    );
  }
}
