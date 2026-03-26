import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../application/auth_notifier.dart';
import '../domain/user_model.dart';
import 'widgets/birth_wheel_picker.dart';

/// Birth datetime input screen with wheel pickers (D-08).
///
/// Features:
/// - Year/month/day/hour scroll wheel pickers
/// - 양력(default)/음력 toggle switch (D-09)
/// - 윤달 checkbox when 음력 selected (D-09)
/// - "시간 모름" button that sets birth_time to null (D-10)
/// - Gender selection toggle
/// - Save button calls authProvider.saveProfile
class BirthInputScreen extends ConsumerStatefulWidget {
  const BirthInputScreen({super.key});

  @override
  ConsumerState<BirthInputScreen> createState() => _BirthInputScreenState();
}

class _BirthInputScreenState extends ConsumerState<BirthInputScreen> {
  // Selected indices for wheel pickers
  int _selectedYearIndex = 80; // default: 2000
  int _selectedMonthIndex = 0; // default: January
  int _selectedDayIndex = 0; // default: 1st
  int _selectedHourIndex = 12; // default: 12시

  // Calendar type (D-09)
  BirthType _birthType = BirthType.solar;
  bool _isLeapMonth = false;

  // Time unknown toggle (D-10)
  bool _timeUnknown = false;

  // Gender
  Gender? _gender;

  // Loading state
  bool _isSaving = false;

  int get _selectedYear => 1920 + _selectedYearIndex;
  int get _selectedMonth => _selectedMonthIndex + 1;
  int get _selectedDay => _selectedDayIndex + 1;
  int get _selectedHour => _selectedHourIndex;

  @override
  Widget build(BuildContext context) {
    final dayItems = BirthWheelPicker.dayItems(_selectedYear, _selectedMonth);

    // Clamp day index if month changed
    if (_selectedDayIndex >= dayItems.length) {
      _selectedDayIndex = dayItems.length - 1;
    }

    return Scaffold(
      appBar: AppBar(
        title: const Text('프로필 설정'),
        automaticallyImplyLeading: false,
      ),
      body: SafeArea(
        child: SingleChildScrollView(
          padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 16),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              // Title
              Text(
                '생년월일시를 입력해주세요',
                style: Theme.of(context).textTheme.headlineMedium,
              ),
              const SizedBox(height: 8),
              Text(
                '정확한 사주 분석을 위해 태어난 시간까지 입력해주세요',
                style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                      color: const Color(0xFFB0B0B0),
                    ),
              ),
              const SizedBox(height: 24),

              // Calendar type toggle (D-09): 양력 ↔ 음력
              _buildCalendarToggle(),
              const SizedBox(height: 8),

              // Leap month checkbox (D-09): only visible when 음력 selected
              if (_birthType == BirthType.lunar) _buildLeapMonthCheckbox(),
              const SizedBox(height: 16),

              // Wheel pickers row (D-08)
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceEvenly,
                children: [
                  BirthWheelPicker(
                    items: BirthWheelPicker.yearItems,
                    label: '년',
                    selectedIndex: _selectedYearIndex,
                    onChanged: (index) => setState(() {
                      _selectedYearIndex = index;
                    }),
                  ),
                  BirthWheelPicker(
                    items: BirthWheelPicker.monthItems,
                    label: '월',
                    selectedIndex: _selectedMonthIndex,
                    onChanged: (index) => setState(() {
                      _selectedMonthIndex = index;
                    }),
                    width: 60,
                  ),
                  BirthWheelPicker(
                    items: dayItems,
                    label: '일',
                    selectedIndex: _selectedDayIndex,
                    onChanged: (index) => setState(() {
                      _selectedDayIndex = index;
                    }),
                    width: 60,
                  ),
                  BirthWheelPicker(
                    items: BirthWheelPicker.hourItems,
                    label: '시',
                    selectedIndex: _selectedHourIndex,
                    isDisabled: _timeUnknown,
                    onChanged: (index) => setState(() {
                      _selectedHourIndex = index;
                    }),
                    width: 60,
                  ),
                ],
              ),
              const SizedBox(height: 16),

              // Time unknown toggle (D-10)
              _buildTimeUnknownToggle(),
              const SizedBox(height: 24),

              // Gender selection
              _buildGenderSelector(),
              const SizedBox(height: 32),

              // Save button
              SizedBox(
                width: double.infinity,
                height: 52,
                child: ElevatedButton(
                  onPressed: _isSaving ? null : _handleSave,
                  style: ElevatedButton.styleFrom(
                    backgroundColor: const Color(0xFF6B3FA0),
                    foregroundColor: Colors.white,
                    shape: RoundedRectangleBorder(
                      borderRadius: BorderRadius.circular(12),
                    ),
                  ),
                  child: _isSaving
                      ? const SizedBox(
                          width: 24,
                          height: 24,
                          child: CircularProgressIndicator(
                            strokeWidth: 2,
                            color: Colors.white,
                          ),
                        )
                      : const Text(
                          '저장',
                          style: TextStyle(
                            fontSize: 18,
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  /// 양력/음력 toggle switch (D-09).
  Widget _buildCalendarToggle() {
    return Row(
      children: [
        const Text(
          '달력 유형',
          style: TextStyle(
            fontSize: 15,
            color: Color(0xFFB0B0B0),
          ),
        ),
        const Spacer(),
        SegmentedButton<BirthType>(
          segments: const [
            ButtonSegment(
              value: BirthType.solar,
              label: Text('양력'),
            ),
            ButtonSegment(
              value: BirthType.lunar,
              label: Text('음력'),
            ),
          ],
          selected: {_birthType},
          onSelectionChanged: (selected) {
            setState(() {
              _birthType = selected.first;
              if (_birthType == BirthType.solar) {
                _isLeapMonth = false;
              }
            });
          },
          style: ButtonStyle(
            foregroundColor: WidgetStateProperty.resolveWith((states) {
              return states.contains(WidgetState.selected)
                  ? Colors.white
                  : const Color(0xFFB0B0B0);
            }),
            backgroundColor: WidgetStateProperty.resolveWith((states) {
              return states.contains(WidgetState.selected)
                  ? const Color(0xFF6B3FA0)
                  : Colors.transparent;
            }),
          ),
        ),
      ],
    );
  }

  /// 윤달 checkbox shown when 음력 is selected (D-09).
  Widget _buildLeapMonthCheckbox() {
    return Row(
      children: [
        Checkbox(
          value: _isLeapMonth,
          onChanged: (value) {
            setState(() {
              _isLeapMonth = value ?? false;
            });
          },
          activeColor: const Color(0xFF6B3FA0),
        ),
        const Text(
          '윤달',
          style: TextStyle(
            fontSize: 15,
            color: Color(0xFFB0B0B0),
          ),
        ),
      ],
    );
  }

  /// "시간 모름" toggle button (D-10).
  Widget _buildTimeUnknownToggle() {
    return Row(
      mainAxisAlignment: MainAxisAlignment.center,
      children: [
        FilterChip(
          label: const Text('시간 모름'),
          selected: _timeUnknown,
          onSelected: (selected) {
            setState(() {
              _timeUnknown = selected;
            });
          },
          selectedColor: const Color(0xFF6B3FA0).withValues(alpha: 0.3),
          checkmarkColor: Colors.white,
          labelStyle: TextStyle(
            color: _timeUnknown
                ? Colors.white
                : const Color(0xFFB0B0B0),
          ),
        ),
      ],
    );
  }

  /// Gender selector: 남 / 여 toggle.
  Widget _buildGenderSelector() {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        const Text(
          '성별 (선택)',
          style: TextStyle(
            fontSize: 15,
            color: Color(0xFFB0B0B0),
          ),
        ),
        const SizedBox(height: 8),
        Row(
          children: [
            Expanded(
              child: ChoiceChip(
                label: const SizedBox(
                  width: double.infinity,
                  child: Text('남', textAlign: TextAlign.center),
                ),
                selected: _gender == Gender.male,
                onSelected: (selected) {
                  setState(() {
                    _gender = selected ? Gender.male : null;
                  });
                },
                selectedColor: const Color(0xFF6B3FA0),
                labelStyle: TextStyle(
                  color: _gender == Gender.male
                      ? Colors.white
                      : const Color(0xFFB0B0B0),
                  fontWeight: FontWeight.w500,
                ),
              ),
            ),
            const SizedBox(width: 12),
            Expanded(
              child: ChoiceChip(
                label: const SizedBox(
                  width: double.infinity,
                  child: Text('여', textAlign: TextAlign.center),
                ),
                selected: _gender == Gender.female,
                onSelected: (selected) {
                  setState(() {
                    _gender = selected ? Gender.female : null;
                  });
                },
                selectedColor: const Color(0xFF6B3FA0),
                labelStyle: TextStyle(
                  color: _gender == Gender.female
                      ? Colors.white
                      : const Color(0xFFB0B0B0),
                  fontWeight: FontWeight.w500,
                ),
              ),
            ),
          ],
        ),
      ],
    );
  }

  /// Handle save button press.
  Future<void> _handleSave() async {
    setState(() {
      _isSaving = true;
    });

    try {
      // Format birth_date as YYYY-MM-DD
      final birthDate =
          '$_selectedYear-${_selectedMonth.toString().padLeft(2, '0')}-${_selectedDay.toString().padLeft(2, '0')}';

      // Format birth_time as HH:00 or null if unknown
      final birthTime = _timeUnknown
          ? null
          : '${_selectedHour.toString().padLeft(2, '0')}:00';

      final profileData = {
        'birth_date': birthDate,
        'birth_time': birthTime,
        'birth_type': _birthType.name,
        'is_leap_month': _isLeapMonth,
        if (_gender != null) 'gender': _gender!.name,
      };

      await ref.read(authProvider.notifier).saveProfile(profileData);
    } finally {
      if (mounted) {
        setState(() {
          _isSaving = false;
        });
      }
    }
  }
}
