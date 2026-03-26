import 'package:flutter/cupertino.dart';
import 'package:flutter/material.dart';

/// Reusable wheel picker widget using CupertinoPicker.
///
/// Used for year/month/day/hour selection in birth datetime input (D-08).
class BirthWheelPicker extends StatelessWidget {
  /// List of items to display in the wheel.
  final List<String> items;

  /// Label shown above the picker.
  final String label;

  /// Currently selected index.
  final int selectedIndex;

  /// Callback when selection changes.
  final ValueChanged<int> onChanged;

  /// Whether this picker is disabled (e.g., hour picker when "시간 모름").
  final bool isDisabled;

  /// Width of the picker column.
  final double width;

  const BirthWheelPicker({
    super.key,
    required this.items,
    required this.label,
    required this.selectedIndex,
    required this.onChanged,
    this.isDisabled = false,
    this.width = 80,
  });

  /// Year picker: 1920-2024 range.
  static List<String> get yearItems =>
      List.generate(105, (i) => '${1920 + i}');

  /// Month picker: 1-12.
  static List<String> get monthItems =>
      List.generate(12, (i) => '${i + 1}');

  /// Day picker: dynamic based on year + month.
  static List<String> dayItems(int year, int month) {
    final daysInMonth = DateTime(year, month + 1, 0).day;
    return List.generate(daysInMonth, (i) => '${i + 1}');
  }

  /// Hour picker: 0-23 (24시간 표기).
  static List<String> get hourItems =>
      List.generate(24, (i) => '$i');

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      width: width,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          // Label
          Text(
            label,
            style: TextStyle(
              fontSize: 14,
              fontWeight: FontWeight.w500,
              color: isDisabled
                  ? const Color(0xFF555555)
                  : const Color(0xFFB0B0B0),
            ),
          ),
          const SizedBox(height: 8),

          // Wheel picker
          SizedBox(
            height: 180,
            child: Opacity(
              opacity: isDisabled ? 0.3 : 1.0,
              child: CupertinoPicker(
                scrollController: FixedExtentScrollController(
                  initialItem: selectedIndex.clamp(0, items.length - 1),
                ),
                itemExtent: 40,
                diameterRatio: 1.2,
                useMagnifier: true,
                magnification: 1.1,
                squeeze: 1.0,
                onSelectedItemChanged: isDisabled ? (_) {} : onChanged,
                selectionOverlay: CupertinoPickerDefaultSelectionOverlay(
                  background: isDisabled
                      ? Colors.transparent
                      : const Color(0xFF6B3FA0).withValues(alpha: 0.15),
                ),
                children: items.map((item) {
                  return Center(
                    child: Text(
                      item,
                      style: TextStyle(
                        fontSize: 20,
                        fontWeight: FontWeight.w400,
                        color: isDisabled
                            ? const Color(0xFF555555)
                            : const Color(0xFFE0E0E0),
                      ),
                    ),
                  );
                }).toList(),
              ),
            ),
          ),
        ],
      ),
    );
  }
}
