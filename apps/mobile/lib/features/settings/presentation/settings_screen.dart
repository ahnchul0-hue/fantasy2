import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../auth/application/auth_notifier.dart';
import '../../auth/domain/auth_state.dart';

/// Settings screen with user info, profile edit, and logout (AUTH-04).
///
/// Features:
/// - User info display (nickname, provider badge)
/// - "프로필 수정" button -> navigates to /profile/edit
/// - "로그아웃" button -> shows confirmation dialog -> calls authNotifier.logout()
/// - "모든 기기 로그아웃" button (future: POST /auth/logout-all)
class SettingsScreen extends ConsumerWidget {
  const SettingsScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('설정'),
      ),
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 24),
          children: [
            // User info section
            _buildUserInfoSection(context, ref),
            const SizedBox(height: 32),

            // Profile edit button
            _buildSettingsTile(
              context,
              icon: Icons.person_outline,
              title: '프로필 수정',
              subtitle: '생년월일시, 성별 정보 수정',
              onTap: () => context.push('/profile/edit'),
            ),
            const Divider(height: 1),

            // Single device logout
            _buildSettingsTile(
              context,
              icon: Icons.logout,
              title: '로그아웃',
              subtitle: '현재 기기에서 로그아웃',
              onTap: () => _showLogoutDialog(context, ref, allDevices: false),
              isDestructive: true,
            ),
            const Divider(height: 1),

            // All device logout
            _buildSettingsTile(
              context,
              icon: Icons.devices,
              title: '모든 기기 로그아웃',
              subtitle: '모든 기기에서 세션 종료',
              onTap: () => _showLogoutDialog(context, ref, allDevices: true),
              isDestructive: true,
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildUserInfoSection(BuildContext context, WidgetRef ref) {
    final repository = ref.watch(authRepositoryProvider);
    final user = repository.currentUser;

    return Card(
      child: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          children: [
            // Avatar
            CircleAvatar(
              radius: 36,
              backgroundColor: const Color(0xFF6B3FA0),
              child: Text(
                user?.nickname?.isNotEmpty == true
                    ? user!.nickname![0]
                    : '?',
                style: const TextStyle(
                  fontSize: 28,
                  color: Colors.white,
                  fontWeight: FontWeight.bold,
                ),
              ),
            ),
            const SizedBox(height: 12),

            // Nickname
            Text(
              user?.nickname ?? '사용자',
              style: Theme.of(context).textTheme.titleLarge?.copyWith(
                    fontWeight: FontWeight.w600,
                  ),
            ),
            const SizedBox(height: 4),

            // Provider badge
            if (user != null)
              Container(
                padding: const EdgeInsets.symmetric(
                  horizontal: 12,
                  vertical: 4,
                ),
                decoration: BoxDecoration(
                  color: _getProviderColor(user.provider.name),
                  borderRadius: BorderRadius.circular(12),
                ),
                child: Text(
                  _getProviderLabel(user.provider.name),
                  style: TextStyle(
                    fontSize: 12,
                    fontWeight: FontWeight.w500,
                    color: _getProviderTextColor(user.provider.name),
                  ),
                ),
              ),
          ],
        ),
      ),
    );
  }

  Widget _buildSettingsTile(
    BuildContext context, {
    required IconData icon,
    required String title,
    required String subtitle,
    required VoidCallback onTap,
    bool isDestructive = false,
  }) {
    final color = isDestructive ? const Color(0xFFCF6679) : null;

    return ListTile(
      leading: Icon(icon, color: color),
      title: Text(
        title,
        style: TextStyle(
          fontWeight: FontWeight.w500,
          color: color,
        ),
      ),
      subtitle: Text(subtitle),
      trailing: const Icon(Icons.chevron_right, size: 20),
      onTap: onTap,
    );
  }

  Future<void> _showLogoutDialog(
    BuildContext context,
    WidgetRef ref, {
    required bool allDevices,
  }) async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (BuildContext context) => AlertDialog(
        title: Text(allDevices ? '모든 기기 로그아웃' : '로그아웃'),
        content: Text(
          allDevices
              ? '모든 기기에서 로그아웃하시겠습니까?'
              : '로그아웃하시겠습니까?',
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(false),
            child: const Text('취소'),
          ),
          TextButton(
            onPressed: () => Navigator.of(context).pop(true),
            style: TextButton.styleFrom(
              foregroundColor: const Color(0xFFCF6679),
            ),
            child: const Text('로그아웃'),
          ),
        ],
      ),
    );

    if (confirmed == true) {
      // Both single and all-device logout use the same flow for now.
      // Future: POST /auth/logout-all for allDevices=true
      await ref.read(authProvider.notifier).logout();
    }
  }

  Color _getProviderColor(String provider) {
    switch (provider) {
      case 'kakao':
        return const Color(0xFFFEE500);
      case 'naver':
        return const Color(0xFF03C75A);
      case 'apple':
        return const Color(0xFF000000);
      case 'google':
        return const Color(0xFFFFFFFF);
      default:
        return const Color(0xFF808080);
    }
  }

  Color _getProviderTextColor(String provider) {
    switch (provider) {
      case 'kakao':
        return const Color(0xFF191919);
      case 'google':
        return const Color(0xFF191919);
      default:
        return Colors.white;
    }
  }

  String _getProviderLabel(String provider) {
    switch (provider) {
      case 'kakao':
        return '카카오';
      case 'naver':
        return '네이버';
      case 'apple':
        return 'Apple';
      case 'google':
        return 'Google';
      default:
        return provider;
    }
  }
}
