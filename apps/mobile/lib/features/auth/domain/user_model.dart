import 'package:freezed_annotation/freezed_annotation.dart';

part 'user_model.freezed.dart';
part 'user_model.g.dart';

/// Social auth provider types.
enum SocialProvider {
  @JsonValue('kakao')
  kakao,
  @JsonValue('naver')
  naver,
  @JsonValue('apple')
  apple,
  @JsonValue('google')
  google,
}

/// Calendar type for birth date (양력 or 음력).
enum BirthType {
  @JsonValue('solar')
  solar,
  @JsonValue('lunar')
  lunar,
}

/// Gender enum.
enum Gender {
  @JsonValue('male')
  male,
  @JsonValue('female')
  female,
}

/// User model with immutable fields and JSON serialization via freezed.
@freezed
class UserModel with _$UserModel {
  const UserModel._();

  const factory UserModel({
    required String id,
    required SocialProvider provider,
    String? email,
    String? nickname,
    @JsonKey(name: 'birth_date') String? birthDate,
    @JsonKey(name: 'birth_time') String? birthTime,
    @JsonKey(name: 'birth_type') @Default(BirthType.solar) BirthType birthType,
    @JsonKey(name: 'is_leap_month') @Default(false) bool isLeapMonth,
    Gender? gender,
    @JsonKey(name: 'created_at') String? createdAt,
  }) = _UserModel;

  factory UserModel.fromJson(Map<String, dynamic> json) =>
      _$UserModelFromJson(json);

  /// Whether the user has completed their birth profile.
  /// New users (is_new=true) will not have birth_date set.
  bool get hasProfile => birthDate != null;
}
