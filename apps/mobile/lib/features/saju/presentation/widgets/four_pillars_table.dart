import 'package:flutter/material.dart';

import '../../domain/five_element.dart';
import '../../domain/saju_profile_model.dart';
import '../../domain/ten_god.dart';

/// Displays the four pillars (사주팔자) in traditional right-to-left format.
///
/// Column order: 시주 | 일주 | 월주 | 년주 (D-08 traditional format)
///
/// Rows:
/// 1. 십신 (ten gods)
/// 2. 천간 (heavenly stems) with 한자 and 한글
/// 3. 지지 (earthly branches) with 한자 and 한글
/// 4. 오행 (five elements) colored by D-09 palette
class FourPillarsTable extends StatelessWidget {
  final ManseryeokData data;

  /// If true, renders a compact version for embedding in other screens.
  final bool compact;

  const FourPillarsTable({
    super.key,
    required this.data,
    this.compact = false,
  });

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    // Traditional right-to-left order: 시주, 일주, 월주, 년주
    final pillars = [data.hour, data.day, data.month, data.year];
    final labels = ['시주', '일주', '월주', '년주'];

    return Column(
      children: [
        // Column header row
        _buildHeaderRow(labels, theme),
        const SizedBox(height: 4),
        // 십신 row (ten gods)
        _buildTenGodRow(pillars, theme),
        const SizedBox(height: 2),
        // 천간 row (heavenly stems)
        _buildStemRow(pillars, theme),
        const SizedBox(height: 2),
        // 지지 row (earthly branches)
        _buildBranchRow(pillars, theme),
        if (!compact) ...[
          const SizedBox(height: 2),
          // 오행 row (elements)
          _buildElementRow(pillars, theme),
        ],
      ],
    );
  }

  Widget _buildHeaderRow(List<String> labels, ThemeData theme) {
    return Row(
      children: labels
          .map(
            (label) => Expanded(
              child: Center(
                child: Text(
                  label,
                  style: theme.textTheme.bodyMedium?.copyWith(
                    fontWeight: FontWeight.w600,
                  ),
                ),
              ),
            ),
          )
          .toList(),
    );
  }

  Widget _buildTenGodRow(List<PillarData?> pillars, ThemeData theme) {
    return Row(
      children: List.generate(pillars.length, (i) {
        final pillar = pillars[i];
        // Day pillar (index 1) shows "(본인)" instead of ten god
        final isDayPillar = i == 1;

        String tenGodText;
        if (pillar == null) {
          tenGodText = '?';
        } else if (isDayPillar) {
          tenGodText = '(본인)';
        } else {
          final tenGod = TenGod.fromString(pillar.tenGod);
          tenGodText = tenGod?.korean ?? '-';
        }

        return Expanded(
          child: Center(
            child: Text(
              tenGodText,
              style: theme.textTheme.bodySmall?.copyWith(
                fontSize: compact ? 10 : 12,
              ),
            ),
          ),
        );
      }),
    );
  }

  Widget _buildStemRow(List<PillarData?> pillars, ThemeData theme) {
    final cellSize = compact ? 40.0 : 56.0;
    return Row(
      children: pillars.map((pillar) {
        if (pillar == null) {
          return Expanded(child: _buildUnknownCell(cellSize, theme));
        }
        final elementColor = _elementColor(pillar.stemElement);
        return Expanded(
          child: _buildPillarCell(
            hanja: pillar.stemHanja,
            korean: pillar.stemKorean,
            color: elementColor,
            size: cellSize,
            theme: theme,
          ),
        );
      }).toList(),
    );
  }

  Widget _buildBranchRow(List<PillarData?> pillars, ThemeData theme) {
    final cellSize = compact ? 40.0 : 56.0;
    return Row(
      children: pillars.map((pillar) {
        if (pillar == null) {
          return Expanded(child: _buildUnknownCell(cellSize, theme));
        }
        final elementColor = _elementColor(pillar.branchElement);
        return Expanded(
          child: _buildPillarCell(
            hanja: pillar.branchHanja,
            korean: pillar.branchKorean,
            color: elementColor,
            size: cellSize,
            theme: theme,
          ),
        );
      }).toList(),
    );
  }

  Widget _buildElementRow(List<PillarData?> pillars, ThemeData theme) {
    return Row(
      children: pillars.map((pillar) {
        if (pillar == null) {
          return Expanded(
            child: Center(
              child: Text('?', style: theme.textTheme.bodySmall),
            ),
          );
        }
        return Expanded(
          child: Center(
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                _elementDot(pillar.stemElement),
                const SizedBox(width: 2),
                _elementDot(pillar.branchElement),
              ],
            ),
          ),
        );
      }).toList(),
    );
  }

  Widget _buildPillarCell({
    required String hanja,
    required String korean,
    required Color color,
    required double size,
    required ThemeData theme,
  }) {
    return Center(
      child: Container(
        width: size,
        height: size,
        decoration: BoxDecoration(
          color: color.withValues(alpha: 0.15),
          borderRadius: BorderRadius.circular(8),
          border: Border.all(color: color.withValues(alpha: 0.4)),
        ),
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Text(
              hanja,
              style: TextStyle(
                fontSize: compact ? 16 : 22,
                fontWeight: FontWeight.bold,
                color: color,
              ),
            ),
            Text(
              korean,
              style: TextStyle(
                fontSize: compact ? 9 : 11,
                color: color.withValues(alpha: 0.8),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildUnknownCell(double size, ThemeData theme) {
    return Center(
      child: Container(
        width: size,
        height: size,
        decoration: BoxDecoration(
          color: Colors.grey.withValues(alpha: 0.1),
          borderRadius: BorderRadius.circular(8),
          border: Border.all(color: Colors.grey.withValues(alpha: 0.3)),
        ),
        child: Center(
          child: Text(
            '?',
            style: TextStyle(
              fontSize: compact ? 18 : 24,
              color: Colors.grey,
            ),
          ),
        ),
      ),
    );
  }

  Widget _elementDot(String elementName) {
    final color = _elementColor(elementName);
    return Container(
      width: 8,
      height: 8,
      decoration: BoxDecoration(
        color: color,
        shape: BoxShape.circle,
      ),
    );
  }

  /// Map element name string to D-09 color.
  Color _elementColor(String elementName) {
    try {
      return FiveElement.fromString(elementName).color;
    } catch (_) {
      return Colors.grey;
    }
  }
}
