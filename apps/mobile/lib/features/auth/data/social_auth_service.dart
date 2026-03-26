import 'package:google_sign_in/google_sign_in.dart';
import 'package:kakao_flutter_sdk/kakao_flutter_sdk.dart' as kakao;
import 'package:flutter_naver_login/flutter_naver_login.dart';
import 'package:sign_in_with_apple/sign_in_with_apple.dart';

import '../domain/user_model.dart';

/// Service handling social authentication with 4 providers.
///
/// Each method authenticates with the native SDK and returns
/// the social access/identity token to be sent to the Gateway.
class SocialAuthService {
  final GoogleSignIn _googleSignIn;

  SocialAuthService({
    GoogleSignIn? googleSignIn,
  }) : _googleSignIn = googleSignIn ?? GoogleSignIn(scopes: ['email']);

  /// Dispatcher method that calls the appropriate provider login.
  Future<String> loginWithProvider(SocialProvider provider) async {
    switch (provider) {
      case SocialProvider.kakao:
        return loginWithKakao();
      case SocialProvider.naver:
        return loginWithNaver();
      case SocialProvider.apple:
        return loginWithApple();
      case SocialProvider.google:
        return loginWithGoogle();
    }
  }

  /// Login with Kakao.
  ///
  /// Checks if KakaoTalk app is installed first:
  /// - If installed: opens KakaoTalk for login
  /// - If not installed: falls back to web-based Kakao Account login
  ///
  /// Returns the Kakao access_token.
  Future<String> loginWithKakao() async {
    kakao.OAuthToken token;

    if (await kakao.isKakaoTalkInstalled()) {
      try {
        token = await kakao.UserApi.instance.loginWithKakaoTalk();
      } catch (_) {
        // KakaoTalk login failed (e.g., user cancelled), fall back to web
        token = await kakao.UserApi.instance.loginWithKakaoAccount();
      }
    } else {
      token = await kakao.UserApi.instance.loginWithKakaoAccount();
    }

    return token.accessToken;
  }

  /// Login with Naver using flutter_naver_login SDK.
  ///
  /// Returns the Naver access_token.
  Future<String> loginWithNaver() async {
    final result = await FlutterNaverLogin.logIn();

    if (result.status == NaverLoginStatus.error) {
      throw Exception('Naver login failed: ${result.errorMessage}');
    }

    final tokenResult = await FlutterNaverLogin.currentAccessToken;
    return tokenResult.accessToken;
  }

  /// Login with Apple using sign_in_with_apple SDK.
  ///
  /// Returns the Apple identity token (JWT).
  Future<String> loginWithApple() async {
    final credential = await SignInWithApple.getAppleIDCredential(
      scopes: [
        AppleIDAuthorizationScopes.email,
        AppleIDAuthorizationScopes.fullName,
      ],
    );

    final identityToken = credential.identityToken;
    if (identityToken == null) {
      throw Exception('Apple login failed: no identity token received');
    }

    return identityToken;
  }

  /// Login with Google using google_sign_in SDK.
  ///
  /// Returns the Google ID token.
  Future<String> loginWithGoogle() async {
    final account = await _googleSignIn.signIn();
    if (account == null) {
      throw Exception('Google login cancelled by user');
    }

    final auth = await account.authentication;
    final idToken = auth.idToken;
    if (idToken == null) {
      throw Exception('Google login failed: no ID token received');
    }

    return idToken;
  }
}
