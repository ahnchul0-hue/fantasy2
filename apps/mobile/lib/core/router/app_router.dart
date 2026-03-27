import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../features/auth/application/auth_notifier.dart';
import '../../features/auth/domain/auth_state.dart';
import '../../features/auth/presentation/birth_input_screen.dart';
import '../../features/auth/presentation/login_screen.dart';
import '../../features/auth/presentation/profile_screen.dart';
import '../../features/saju/presentation/manseryeok_screen.dart';
import '../../features/saju/presentation/saju_reading_screen.dart';
import '../../features/settings/presentation/settings_screen.dart';

/// Listenable adapter that bridges Riverpod auth state to go_router.
///
/// go_router's refreshListenable requires a [Listenable], so this adapter
/// converts auth state changes into notifications for the router.
class AuthNotifierListenable extends ChangeNotifier {
  final Ref _ref;
  late final ProviderSubscription<AsyncValue<AuthState>> _subscription;

  AuthNotifierListenable(this._ref) {
    _subscription = _ref.listen<AsyncValue<AuthState>>(
      authProvider,
      (_, __) => notifyListeners(),
    );
  }

  @override
  void dispose() {
    _subscription.close();
    super.dispose();
  }
}

/// Riverpod provider for the auth-aware go_router instance.
///
/// Redirect logic:
/// - unauthenticated + not on /login -> redirect to /login
/// - needsProfile + not on /birth-input -> redirect to /birth-input
/// - authenticated + on /login or /birth-input -> redirect to /
final routerProvider = Provider<GoRouter>((ref) {
  final authListenable = AuthNotifierListenable(ref);

  ref.onDispose(() => authListenable.dispose());

  return GoRouter(
    initialLocation: '/',
    refreshListenable: authListenable,
    redirect: (BuildContext context, GoRouterState state) {
      final authState = ref.read(authProvider);
      final currentPath = state.matchedLocation;

      // While loading, don't redirect
      if (authState.isLoading) return null;

      final status = authState.valueOrNull?.status ?? AuthStatus.initial;

      // Still in initial state (checking token), don't redirect yet
      if (status == AuthStatus.initial) return null;

      final isOnLogin = currentPath == '/login';
      final isOnBirthInput = currentPath == '/birth-input';

      switch (status) {
        case AuthStatus.unauthenticated:
          // Not logged in -> must go to login
          return isOnLogin ? null : '/login';

        case AuthStatus.needsProfile:
          // Logged in but no profile -> must go to birth input
          return isOnBirthInput ? null : '/birth-input';

        case AuthStatus.authenticated:
          // Fully authenticated -> redirect away from auth screens
          if (isOnLogin || isOnBirthInput) return '/';
          return null;

        case AuthStatus.initial:
          return null;
      }
    },
    routes: [
      GoRoute(
        path: '/',
        name: 'home',
        builder: (context, state) => const _HomeScreenPlaceholder(),
      ),
      GoRoute(
        path: '/login',
        name: 'login',
        builder: (context, state) => const LoginScreen(),
      ),
      GoRoute(
        path: '/birth-input',
        name: 'birth-input',
        builder: (context, state) => const BirthInputScreen(),
      ),
      GoRoute(
        path: '/settings',
        name: 'settings',
        builder: (context, state) => const SettingsScreen(),
      ),
      GoRoute(
        path: '/profile/edit',
        name: 'profile-edit',
        builder: (context, state) => const ProfileScreen(),
      ),
      GoRoute(
        path: '/saju/manseryeok',
        name: 'manseryeok',
        builder: (context, state) => const ManseryeokScreen(),
      ),
      GoRoute(
        path: '/saju/reading',
        name: 'saju-reading',
        builder: (context, state) {
          final readingType =
              state.uri.queryParameters['type'] ?? 'basic';
          return SajuReadingScreen(readingType: readingType);
        },
      ),
    ],
  );
});

/// Temporary home screen placeholder until the actual home screen is built.
class _HomeScreenPlaceholder extends StatelessWidget {
  const _HomeScreenPlaceholder();

  @override
  Widget build(BuildContext context) {
    return const Scaffold(
      body: Center(
        child: Text('사주천명 - Home'),
      ),
    );
  }
}
