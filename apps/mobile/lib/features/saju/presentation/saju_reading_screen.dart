import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../application/saju_reading_notifier.dart';
import 'widgets/four_pillars_table.dart';
import 'widgets/streaming_text.dart';

/// Screen displaying the AI saju reading result with streaming text.
///
/// Composites:
/// - Compact FourPillarsTable at top (mini version)
/// - Scrollable AI interpretation section below
/// - Loading indicator during computation
/// - Blinking cursor during SSE streaming
/// - "다시 분석" retry button on error
/// - "캐시됨" badge for cached responses
class SajuReadingScreen extends ConsumerWidget {
  /// The type of reading to request (basic, personality, aptitude).
  final String readingType;

  const SajuReadingScreen({
    super.key,
    this.readingType = 'basic',
  });

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final state = ref.watch(sajuReadingProvider);
    final theme = Theme.of(context);

    return Scaffold(
      appBar: AppBar(
        title: Text(_readingTitle(readingType)),
        actions: [
          if (state.cached)
            Padding(
              padding: const EdgeInsets.only(right: 12),
              child: Chip(
                label: const Text('캐시됨'),
                labelStyle: theme.textTheme.bodySmall?.copyWith(fontSize: 11),
                padding: EdgeInsets.zero,
                visualDensity: VisualDensity.compact,
                backgroundColor: theme.colorScheme.secondary.withValues(alpha: 0.2),
              ),
            ),
        ],
      ),
      body: _buildBody(state, theme, ref),
    );
  }

  Widget _buildBody(
    SajuReadingState state,
    ThemeData theme,
    WidgetRef ref,
  ) {
    switch (state.status) {
      case ReadingStatus.idle:
        return const Center(
          child: Text('분석을 시작합니다...'),
        );

      case ReadingStatus.computingSaju:
        return const Center(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              CircularProgressIndicator(),
              SizedBox(height: 16),
              Text('분석 중...'),
              SizedBox(height: 8),
              Text(
                '만세력을 계산하고 AI가 해석을 생성합니다',
                style: TextStyle(fontSize: 13, color: Colors.grey),
              ),
            ],
          ),
        );

      case ReadingStatus.error:
        return Center(
          child: Padding(
            padding: const EdgeInsets.all(24),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(
                  Icons.error_outline,
                  size: 48,
                  color: theme.colorScheme.error,
                ),
                const SizedBox(height: 16),
                Text(
                  state.errorMessage ?? '오류가 발생했습니다',
                  style: theme.textTheme.bodyLarge,
                  textAlign: TextAlign.center,
                ),
                const SizedBox(height: 24),
                FilledButton.icon(
                  onPressed: () {
                    ref.read(sajuReadingProvider.notifier).reset();
                  },
                  icon: const Icon(Icons.refresh),
                  label: const Text('다시 분석'),
                ),
              ],
            ),
          ),
        );

      case ReadingStatus.streamingInterpretation:
      case ReadingStatus.complete:
        return _buildContent(state, theme);
    }
  }

  Widget _buildContent(SajuReadingState state, ThemeData theme) {
    return SingleChildScrollView(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Compact four pillars table
          if (state.sajuData != null) ...[
            FourPillarsTable(
              data: state.sajuData!,
              compact: true,
            ),
            const SizedBox(height: 16),
            Divider(color: theme.dividerColor.withValues(alpha: 0.3)),
            const SizedBox(height: 16),
          ],

          // AI interpretation with streaming text
          StreamingText(
            text: state.interpretationText,
            isStreaming: state.status == ReadingStatus.streamingInterpretation,
          ),

          // Completion indicator
          if (state.status == ReadingStatus.complete &&
              state.interpretationText.isNotEmpty) ...[
            const SizedBox(height: 24),
            Center(
              child: Text(
                '--- 분석 완료 ---',
                style: theme.textTheme.bodySmall?.copyWith(
                  color: theme.hintColor,
                ),
              ),
            ),
          ],

          // Bottom padding for scroll
          const SizedBox(height: 48),
        ],
      ),
    );
  }

  /// Get Korean title for reading type.
  String _readingTitle(String type) {
    return switch (type) {
      'basic' => '기본 사주 분석',
      'personality' => '성격 분석',
      'aptitude' => '적성 분석',
      _ => '사주 분석',
    };
  }
}
