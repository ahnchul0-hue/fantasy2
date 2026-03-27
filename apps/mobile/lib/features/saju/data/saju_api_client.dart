import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/network/dio_client.dart';
import '../domain/saju_profile_model.dart';
import '../domain/saju_reading_model.dart';
import 'sse_parser.dart';

/// API client for saju-related endpoints on the gateway.
///
/// Provides:
/// - [getManseryeok]: Non-streaming 만세력 data fetch
/// - [streamReading]: SSE streaming AI saju interpretation
/// - [postReading]: Non-streaming fallback for AI interpretation
class SajuApiClient {
  final Dio _dio;

  SajuApiClient(this._dio);

  /// 만세력 조회 (non-streaming).
  ///
  /// Returns structured pillar data without AI interpretation.
  Future<ManseryeokData> getManseryeok({
    required String birthDate,
    String? birthTime,
    String calendarType = 'solar',
    bool? isLeapMonth,
    String? gender,
  }) async {
    final response = await _dio.get<Map<String, dynamic>>(
      '/api/saju/manseryeok',
      queryParameters: {
        'birth_date': birthDate,
        if (birthTime != null) 'birth_time': birthTime,
        'calendar_type': calendarType,
        if (isLeapMonth != null) 'is_leap_month': isLeapMonth.toString(),
        if (gender != null) 'gender': gender,
      },
    );
    return ManseryeokData.fromJson(response.data!);
  }

  /// AI 사주 분석 (SSE streaming).
  ///
  /// Returns a stream of [SseEvent] with these event types:
  /// - `saju_data`: Structured pillar data JSON
  /// - `interpretation`: Incremental AI text chunk
  /// - `cached`: Full cached interpretation text
  /// - `warning`: Validation warning (e.g., anti-hallucination)
  /// - `done`: Stream complete
  Stream<SseEvent> streamReading({
    required String birthDate,
    String? birthTime,
    String calendarType = 'solar',
    bool? isLeapMonth,
    String? gender,
    String readingType = 'basic',
  }) async* {
    final response = await _dio.get<ResponseBody>(
      '/api/saju/reading/stream',
      queryParameters: {
        'birth_date': birthDate,
        if (birthTime != null) 'birth_time': birthTime,
        'calendar_type': calendarType,
        if (isLeapMonth != null) 'is_leap_month': isLeapMonth.toString(),
        if (gender != null) 'gender': gender,
        'reading_type': readingType,
      },
      options: Options(responseType: ResponseType.stream),
    );

    final stream = response.data!.stream;
    yield* parseSseStream(stream);
  }

  /// AI 사주 분석 (non-streaming fallback).
  ///
  /// Returns the complete reading at once. Use when SSE is not
  /// supported or for retry after streaming failure.
  Future<SajuReading> postReading({
    required String birthDate,
    String? birthTime,
    String calendarType = 'solar',
    bool? isLeapMonth,
    String? gender,
    String readingType = 'basic',
  }) async {
    final response = await _dio.post<Map<String, dynamic>>(
      '/api/saju/reading',
      data: {
        'birth_date': birthDate,
        if (birthTime != null) 'birth_time': birthTime,
        'calendar_type': calendarType,
        if (isLeapMonth != null) 'is_leap_month': isLeapMonth,
        if (gender != null) 'gender': gender,
        'reading_type': readingType,
      },
    );
    return SajuReading.fromJson(response.data!);
  }
}

/// Riverpod provider for [SajuApiClient].
///
/// Uses the authenticated Dio instance (with AuthInterceptor)
/// since saju endpoints require authentication.
final sajuApiClientProvider = Provider<SajuApiClient>((ref) {
  final dio = ref.read(dioProvider);
  return SajuApiClient(dio);
});
