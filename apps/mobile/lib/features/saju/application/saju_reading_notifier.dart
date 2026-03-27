import 'dart:convert';

import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:freezed_annotation/freezed_annotation.dart';

import '../data/saju_api_client.dart';
import '../domain/saju_profile_model.dart';

part 'saju_reading_notifier.freezed.dart';

/// Status of the saju reading process.
enum ReadingStatus {
  /// No reading in progress.
  idle,

  /// Computing 만세력 (saju pillars).
  computingSaju,

  /// Receiving AI interpretation via SSE streaming.
  streamingInterpretation,

  /// Reading complete (data + interpretation available).
  complete,

  /// Error occurred during reading.
  error,
}

/// Immutable state for the saju reading process.
@freezed
class SajuReadingState with _$SajuReadingState {
  const factory SajuReadingState({
    @Default(ReadingStatus.idle) ReadingStatus status,
    ManseryeokData? sajuData,
    @Default('') String interpretationText,
    String? errorMessage,
    @Default(false) bool cached,
  }) = _SajuReadingState;
}

/// Manages the saju reading lifecycle: fetch -> stream -> complete.
///
/// State transitions:
/// 1. idle -> computingSaju (request sent)
/// 2. computingSaju -> streamingInterpretation (saju_data received, AI streaming)
/// 3. streamingInterpretation -> complete (done event received)
/// 4. any -> error (on exception)
class SajuReadingNotifier extends StateNotifier<SajuReadingState> {
  final SajuApiClient _apiClient;

  SajuReadingNotifier(this._apiClient) : super(const SajuReadingState());

  /// Start saju reading with SSE streaming.
  ///
  /// Streams events from the gateway and updates state progressively:
  /// - `saju_data` event: Sets [sajuData] and transitions to streamingInterpretation
  /// - `interpretation` event: Appends text chunk to [interpretationText]
  /// - `cached` event: Sets full cached text
  /// - `done` event: Transitions to complete
  Future<void> startReading({
    required String birthDate,
    String? birthTime,
    String calendarType = 'solar',
    bool? isLeapMonth,
    String? gender,
    String readingType = 'basic',
  }) async {
    state = const SajuReadingState(status: ReadingStatus.computingSaju);

    try {
      final stream = _apiClient.streamReading(
        birthDate: birthDate,
        birthTime: birthTime,
        calendarType: calendarType,
        isLeapMonth: isLeapMonth,
        gender: gender,
        readingType: readingType,
      );

      String fullText = '';

      await for (final event in stream) {
        switch (event.event) {
          case 'saju_data':
            final data = ManseryeokData.fromJson(
              jsonDecode(event.data) as Map<String, dynamic>,
            );
            state = state.copyWith(
              status: ReadingStatus.streamingInterpretation,
              sajuData: data,
            );

          case 'interpretation':
            fullText += event.data;
            state = state.copyWith(interpretationText: fullText);

          case 'cached':
            fullText = event.data;
            state = state.copyWith(
              interpretationText: fullText,
              cached: true,
            );

          case 'done':
            state = state.copyWith(status: ReadingStatus.complete);

          case 'warning':
            // Validation warning -- log but still show result
            debugPrint('Saju reading warning: ${event.data}');

          default:
            // Unknown event type -- ignore for forward compatibility
            break;
        }
      }
    } catch (e) {
      state = state.copyWith(
        status: ReadingStatus.error,
        errorMessage: _getErrorMessage(e),
      );
    }
  }

  /// Get 만세력 data only (no AI interpretation).
  ///
  /// Used for the manseryeok-only screen.
  Future<void> loadManseryeok({
    required String birthDate,
    String? birthTime,
    String calendarType = 'solar',
    bool? isLeapMonth,
    String? gender,
  }) async {
    state = const SajuReadingState(status: ReadingStatus.computingSaju);
    try {
      final data = await _apiClient.getManseryeok(
        birthDate: birthDate,
        birthTime: birthTime,
        calendarType: calendarType,
        isLeapMonth: isLeapMonth,
        gender: gender,
      );
      state = SajuReadingState(
        status: ReadingStatus.complete,
        sajuData: data,
      );
    } catch (e) {
      state = SajuReadingState(
        status: ReadingStatus.error,
        errorMessage: _getErrorMessage(e),
      );
    }
  }

  /// Reset state to idle (e.g., when navigating away).
  void reset() {
    state = const SajuReadingState();
  }

  /// Extract a user-friendly Korean error message.
  String _getErrorMessage(Object error) {
    final message = error.toString();

    if (message.contains('network') || message.contains('SocketException')) {
      return '네트워크 연결을 확인해주세요';
    }
    if (message.contains('timeout') || message.contains('Timeout')) {
      return '서버 응답 시간이 초과되었습니다. 다시 시도해주세요';
    }
    if (message.contains('401') || message.contains('Unauthorized')) {
      return '인증이 만료되었습니다. 다시 로그인해주세요';
    }
    return '사주 분석 중 오류가 발생했습니다. 다시 시도해주세요';
  }
}

/// Riverpod provider for saju reading state management.
///
/// Usage:
/// ```dart
/// final state = ref.watch(sajuReadingProvider);
/// ref.read(sajuReadingProvider.notifier).startReading(birthDate: '1990-01-15');
/// ```
final sajuReadingProvider =
    StateNotifierProvider<SajuReadingNotifier, SajuReadingState>((ref) {
  return SajuReadingNotifier(ref.read(sajuApiClientProvider));
});
