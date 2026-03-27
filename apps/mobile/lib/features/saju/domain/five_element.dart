import 'package:flutter/material.dart';

/// The five elements (오행) used in Korean saju astrology.
///
/// Each element maps to its traditional 한자, 한글 name, and a modern
/// D-09 color palette for UI display.
enum FiveElement {
  wood,
  fire,
  earth,
  metal,
  water;

  /// Traditional 한자 representation.
  String get hanja => switch (this) {
        FiveElement.wood => '木',
        FiveElement.fire => '火',
        FiveElement.earth => '土',
        FiveElement.metal => '金',
        FiveElement.water => '水',
      };

  /// Korean name.
  String get korean => switch (this) {
        FiveElement.wood => '목',
        FiveElement.fire => '화',
        FiveElement.earth => '토',
        FiveElement.metal => '금',
        FiveElement.water => '수',
      };

  /// D-09 modern color palette for UI rendering.
  Color get color => switch (this) {
        FiveElement.wood => const Color(0xFF2E8B57), // SeaGreen
        FiveElement.fire => const Color(0xFFFF6B6B), // Coral
        FiveElement.earth => const Color(0xFFFFB347), // Amber
        FiveElement.metal => const Color(0xFFB8C4D0), // Slate
        FiveElement.water => const Color(0xFF4A6FA5), // Indigo
      };

  /// Parse from API string value (e.g. "wood", "fire").
  static FiveElement fromString(String value) {
    return FiveElement.values.firstWhere(
      (e) => e.name == value.toLowerCase(),
      orElse: () => throw ArgumentError('Unknown FiveElement: $value'),
    );
  }
}
