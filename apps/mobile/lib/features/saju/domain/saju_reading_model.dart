import 'package:freezed_annotation/freezed_annotation.dart';

import 'saju_profile_model.dart';

part 'saju_reading_model.freezed.dart';
part 'saju_reading_model.g.dart';

/// Complete saju reading result including structured data and AI interpretation.
///
/// Combines the 만세력 calculation data (structured) with the AI-generated
/// interpretation text. The [cached] flag indicates whether this response
/// came from Redis cache or was freshly generated.
@freezed
class SajuReading with _$SajuReading {
  const factory SajuReading({
    @JsonKey(name: 'saju_data') required ManseryeokData sajuData,
    required String interpretation,
    @JsonKey(name: 'reading_type') required String readingType,
    @Default(false) bool cached,
  }) = _SajuReading;

  factory SajuReading.fromJson(Map<String, dynamic> json) =>
      _$SajuReadingFromJson(json);
}
