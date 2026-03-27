import 'package:flutter/material.dart';

import '../../domain/five_element.dart';

/// Horizontal bar chart showing the 오행 분포 (five element distribution).
///
/// Each bar is colored using the D-09 color palette:
/// - 木 (wood) = SeaGreen (0xFF2E8B57)
/// - 火 (fire) = Coral (0xFFFF6B6B)
/// - 土 (earth) = Amber (0xFFFFB347)
/// - 金 (metal) = Slate (0xFFB8C4D0)
/// - 水 (water) = Indigo (0xFF4A6FA5)
class ElementChart extends StatelessWidget {
  /// Map of element name to count (e.g., {"wood": 3, "fire": 1, ...}).
  final Map<String, int> elementBalance;

  const ElementChart({
    super.key,
    required this.elementBalance,
  });

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final maxCount = elementBalance.values.fold<int>(
      1,
      (max, v) => v > max ? v : max,
    );

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          '오행 분포',
          style: theme.textTheme.bodyMedium?.copyWith(
            fontWeight: FontWeight.w600,
          ),
        ),
        const SizedBox(height: 8),
        ...FiveElement.values.map(
          (element) => _buildBar(element, maxCount, theme),
        ),
      ],
    );
  }

  Widget _buildBar(FiveElement element, int maxCount, ThemeData theme) {
    final count = elementBalance[element.name] ?? 0;
    final fraction = count / maxCount;

    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 3),
      child: Row(
        children: [
          // Element label (한자 + 한글)
          SizedBox(
            width: 44,
            child: Text(
              '${element.hanja} ${element.korean}',
              style: TextStyle(
                fontSize: 12,
                color: element.color,
                fontWeight: FontWeight.w500,
              ),
            ),
          ),
          const SizedBox(width: 8),
          // Animated bar
          Expanded(
            child: LayoutBuilder(
              builder: (context, constraints) {
                return Stack(
                  children: [
                    // Background track
                    Container(
                      height: 20,
                      decoration: BoxDecoration(
                        color: element.color.withValues(alpha: 0.1),
                        borderRadius: BorderRadius.circular(4),
                      ),
                    ),
                    // Filled bar
                    AnimatedContainer(
                      duration: const Duration(milliseconds: 600),
                      curve: Curves.easeOut,
                      height: 20,
                      width: constraints.maxWidth * fraction,
                      decoration: BoxDecoration(
                        color: element.color.withValues(alpha: 0.7),
                        borderRadius: BorderRadius.circular(4),
                      ),
                    ),
                  ],
                );
              },
            ),
          ),
          const SizedBox(width: 8),
          // Count label
          SizedBox(
            width: 20,
            child: Text(
              '$count',
              textAlign: TextAlign.right,
              style: TextStyle(
                fontSize: 13,
                fontWeight: FontWeight.bold,
                color: element.color,
              ),
            ),
          ),
        ],
      ),
    );
  }
}
