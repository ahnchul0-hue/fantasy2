/// Authentication status enum representing the 4 possible auth states.
///
/// - [initial]: App startup, checking stored token
/// - [authenticated]: Logged in + profile complete (birth_date set)
/// - [unauthenticated]: Not logged in or logged out
/// - [needsProfile]: Logged in but birth_date is null (new user per D-02)
enum AuthStatus {
  initial,
  authenticated,
  unauthenticated,
  needsProfile,
}

/// Combined auth state holding status and optional user/error info.
class AuthState {
  final AuthStatus status;
  final String? errorMessage;

  const AuthState({
    this.status = AuthStatus.initial,
    this.errorMessage,
  });

  const AuthState.initial() : this(status: AuthStatus.initial);

  const AuthState.authenticated() : this(status: AuthStatus.authenticated);

  const AuthState.unauthenticated() : this(status: AuthStatus.unauthenticated);

  const AuthState.needsProfile() : this(status: AuthStatus.needsProfile);

  AuthState copyWith({
    AuthStatus? status,
    String? errorMessage,
  }) {
    return AuthState(
      status: status ?? this.status,
      errorMessage: errorMessage ?? this.errorMessage,
    );
  }

  bool get isAuthenticated => status == AuthStatus.authenticated;
  bool get isUnauthenticated => status == AuthStatus.unauthenticated;
  bool get isInitial => status == AuthStatus.initial;
  bool get needsProfileSetup => status == AuthStatus.needsProfile;
}
