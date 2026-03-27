import 'package:freezed_annotation/freezed_annotation.dart';

part 'saju_profile_model.freezed.dart';
part 'saju_profile_model.g.dart';

/// Hidden stem data within an earthly branch (지장간).
@freezed
class HiddenStemData with _$HiddenStemData {
  const factory HiddenStemData({
    required String hanja,
    required String korean,
    required String element,
  }) = _HiddenStemData;

  factory HiddenStemData.fromJson(Map<String, dynamic> json) =>
      _$HiddenStemDataFromJson(json);
}

/// Data for a single pillar (주) in the four pillars (사주).
///
/// Contains the heavenly stem (천간), earthly branch (지지),
/// their elements, ten god relation, and hidden stems (지장간).
@freezed
class PillarData with _$PillarData {
  const factory PillarData({
    @JsonKey(name: 'stem_hanja') required String stemHanja,
    @JsonKey(name: 'stem_korean') required String stemKorean,
    @JsonKey(name: 'stem_element') required String stemElement,
    @JsonKey(name: 'branch_hanja') required String branchHanja,
    @JsonKey(name: 'branch_korean') required String branchKorean,
    @JsonKey(name: 'branch_element') required String branchElement,
    @JsonKey(name: 'ten_god') String? tenGod,
    @JsonKey(name: 'hidden_stems') required List<HiddenStemData> hiddenStems,
  }) = _PillarData;

  factory PillarData.fromJson(Map<String, dynamic> json) =>
      _$PillarDataFromJson(json);
}

/// Full 만세력 data including all four pillars and element balance.
///
/// This is the structured saju calculation result returned by the
/// Rust backend via the gateway API.
@freezed
class ManseryeokData with _$ManseryeokData {
  const factory ManseryeokData({
    required PillarData year,
    required PillarData month,
    required PillarData day,
    PillarData? hour,
    @JsonKey(name: 'element_balance') required Map<String, int> elementBalance,
    @JsonKey(name: 'solar_date') required String solarDate,
    @JsonKey(name: 'lunar_date') required String lunarDate,
    @JsonKey(name: 'birth_time') String? birthTime,
    @JsonKey(name: 'timezone_note') required String timezoneNote,
  }) = _ManseryeokData;

  factory ManseryeokData.fromJson(Map<String, dynamic> json) =>
      _$ManseryeokDataFromJson(json);
}
