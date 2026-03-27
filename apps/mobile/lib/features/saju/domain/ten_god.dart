/// The ten gods (십신) used in Korean saju astrology.
///
/// Ten gods describe the relationship between the day stem (일간)
/// and other stems in the four pillars.
enum TenGod {
  biGyeon,
  geobJae,
  sikSin,
  sangGwan,
  pyeonIn,
  jeongIn,
  pyeonJae,
  jeongJae,
  pyeonGwan,
  jeongGwan;

  /// Korean name (한글).
  String get korean => switch (this) {
        TenGod.biGyeon => '비견',
        TenGod.geobJae => '겁재',
        TenGod.sikSin => '식신',
        TenGod.sangGwan => '상관',
        TenGod.pyeonIn => '편인',
        TenGod.jeongIn => '정인',
        TenGod.pyeonJae => '편재',
        TenGod.jeongJae => '정재',
        TenGod.pyeonGwan => '편관',
        TenGod.jeongGwan => '정관',
      };

  /// Traditional 한자 representation.
  String get hanja => switch (this) {
        TenGod.biGyeon => '比肩',
        TenGod.geobJae => '劫財',
        TenGod.sikSin => '食神',
        TenGod.sangGwan => '傷官',
        TenGod.pyeonIn => '偏印',
        TenGod.jeongIn => '正印',
        TenGod.pyeonJae => '偏財',
        TenGod.jeongJae => '正財',
        TenGod.pyeonGwan => '偏官',
        TenGod.jeongGwan => '正官',
      };

  /// Parse from API snake_case string (e.g. "bi_gyeon", "geob_jae").
  static TenGod? fromString(String? value) {
    if (value == null) return null;
    final mapping = {
      'bi_gyeon': TenGod.biGyeon,
      'geob_jae': TenGod.geobJae,
      'sik_sin': TenGod.sikSin,
      'sang_gwan': TenGod.sangGwan,
      'pyeon_in': TenGod.pyeonIn,
      'jeong_in': TenGod.jeongIn,
      'pyeon_jae': TenGod.pyeonJae,
      'jeong_jae': TenGod.jeongJae,
      'pyeon_gwan': TenGod.pyeonGwan,
      'jeong_gwan': TenGod.jeongGwan,
    };
    return mapping[value.toLowerCase()];
  }
}
