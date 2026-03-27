import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../application/saju_reading_notifier.dart';
import '../domain/saju_profile_model.dart';
import 'widgets/element_chart.dart';
import 'widgets/four_pillars_table.dart';

/// Screen displaying the 만세력 (structured saju pillar data).
///
/// Shows:
/// - FourPillarsTable in traditional 시주/일주/월주/년주 format
/// - ElementChart (오행 분포 bar chart)
/// - 지장간 section (collapsible hidden stems)
/// - Solar/Lunar date display
/// - Timezone note
class ManseryeokScreen extends ConsumerWidget {
  const ManseryeokScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final state = ref.watch(sajuReadingProvider);
    final theme = Theme.of(context);

    return Scaffold(
      appBar: AppBar(
        title: const Text('나의 사주팔자'),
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
          child: Text('사주 데이터를 불러오는 중...'),
        );

      case ReadingStatus.computingSaju:
        return const Center(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              CircularProgressIndicator(),
              SizedBox(height: 16),
              Text('만세력 계산 중...'),
            ],
          ),
        );

      case ReadingStatus.error:
        return Center(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(Icons.error_outline, size: 48, color: theme.colorScheme.error),
              const SizedBox(height: 16),
              Text(
                state.errorMessage ?? '오류가 발생했습니다',
                style: theme.textTheme.bodyLarge,
                textAlign: TextAlign.center,
              ),
              const SizedBox(height: 24),
              FilledButton.icon(
                onPressed: () {
                  // Retry: caller should re-invoke loadManseryeok
                  ref.read(sajuReadingProvider.notifier).reset();
                },
                icon: const Icon(Icons.refresh),
                label: const Text('다시 시도'),
              ),
            ],
          ),
        );

      case ReadingStatus.streamingInterpretation:
      case ReadingStatus.complete:
        final sajuData = state.sajuData;
        if (sajuData == null) {
          return const Center(child: Text('데이터 없음'));
        }
        return _buildContent(sajuData, theme);
    }
  }

  Widget _buildContent(ManseryeokData data, ThemeData theme) {
    return SingleChildScrollView(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Four Pillars Table
          FourPillarsTable(data: data),
          const SizedBox(height: 24),

          // Divider
          Divider(color: theme.dividerColor.withValues(alpha: 0.3)),
          const SizedBox(height: 16),

          // Element Chart (오행 분포)
          ElementChart(elementBalance: data.elementBalance),
          const SizedBox(height: 24),

          // 지장간 Section (collapsible)
          _buildHiddenStemsSection(data, theme),
          const SizedBox(height: 24),

          // Date info
          _buildDateInfo(data, theme),
        ],
      ),
    );
  }

  Widget _buildHiddenStemsSection(ManseryeokData data, ThemeData theme) {
    final pillars = [
      ('시주', data.hour),
      ('일주', data.day),
      ('월주', data.month),
      ('년주', data.year),
    ];

    return ExpansionTile(
      title: Text(
        '지장간 (숨겨진 천간)',
        style: theme.textTheme.bodyMedium?.copyWith(
          fontWeight: FontWeight.w600,
        ),
      ),
      tilePadding: EdgeInsets.zero,
      childrenPadding: const EdgeInsets.only(top: 8),
      children: pillars.map((entry) {
        final label = entry.$1;
        final pillar = entry.$2;
        if (pillar == null) {
          return ListTile(
            dense: true,
            title: Text('$label: 시간 미상'),
          );
        }
        final stems = pillar.hiddenStems
            .map((h) => '${h.hanja}(${h.korean})')
            .join(', ');
        return ListTile(
          dense: true,
          title: Text(
            '$label: ${stems.isEmpty ? '없음' : stems}',
            style: theme.textTheme.bodySmall,
          ),
        );
      }).toList(),
    );
  }

  Widget _buildDateInfo(ManseryeokData data, ThemeData theme) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          children: [
            Icon(Icons.calendar_today, size: 14, color: theme.hintColor),
            const SizedBox(width: 6),
            Text(
              '양력: ${data.solarDate}',
              style: theme.textTheme.bodySmall,
            ),
          ],
        ),
        const SizedBox(height: 4),
        Row(
          children: [
            Icon(Icons.calendar_month, size: 14, color: theme.hintColor),
            const SizedBox(width: 6),
            Text(
              '음력: ${data.lunarDate}',
              style: theme.textTheme.bodySmall,
            ),
          ],
        ),
        if (data.birthTime != null) ...[
          const SizedBox(height: 4),
          Row(
            children: [
              Icon(Icons.access_time, size: 14, color: theme.hintColor),
              const SizedBox(width: 6),
              Text(
                '출생시간: ${data.birthTime}',
                style: theme.textTheme.bodySmall,
              ),
            ],
          ),
        ],
        const SizedBox(height: 4),
        Row(
          children: [
            Icon(Icons.info_outline, size: 14, color: theme.hintColor),
            const SizedBox(width: 6),
            Expanded(
              child: Text(
                data.timezoneNote,
                style: theme.textTheme.bodySmall?.copyWith(
                  fontStyle: FontStyle.italic,
                ),
              ),
            ),
          ],
        ),
      ],
    );
  }
}
