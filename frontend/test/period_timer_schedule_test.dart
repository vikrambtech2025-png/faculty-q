import 'package:flutter_test/flutter_test.dart';
import 'package:frontend/models/period_timer_schedule.dart';

void main() {
  const payload = <String, dynamic>{
    '0': [
      {'period': 1, 'start': '09:00', 'end': '10:00', 'subject': 'DS', 'faculty': 'Alice'},
      {'period': 2, 'start': '10:00', 'end': '11:00', 'subject': 'DS', 'faculty': 'Alice'},
    ],
    '1': [
      {'period': 1, 'start': '09:00', 'end': '10:00', 'subject': 'OS', 'faculty': 'Bob'},
    ],
    '2': [
      {'period': 1, 'start': '11:00', 'end': '12:00', 'subject': 'OS', 'faculty': 'Bob'},
    ],
  };

  test('converts Faculty Q week data to the Period Timer schedule', () {
    final s = Schedule.fromWeekData(payload);
    expect(s.periods.length, 2);
    expect(s.periods.first.time, '09:00-10:00'); // most common P1 time
    expect(s.timetable['Monday']![1].subject, 'DS');
    expect(s.timetable['Tuesday']![0].faculty, 'Bob');
  });

  test('keeps a day-specific class time so its alarm stays correct', () {
    final s = Schedule.fromWeekData(payload);
    final wednesday = s.timetable['Wednesday']!.first;
    expect(wednesday.hasCustomTime, isTrue);
    expect(wednesday.time, '11:00-12:00');
    expect(s.timetable['Monday']!.first.hasCustomTime, isFalse);
  });

  test('JSON round trip preserves the local edits', () {
    final s = Schedule.fromWeekData(payload);
    s.timetable['Monday']!.first.subject = 'Edited';
    final restored = Schedule.fromJsonString(s.toJsonString());
    expect(restored.timetable['Monday']!.first.subject, 'Edited');
    expect(restored.timetable['Wednesday']!.first.time, '11:00-12:00');
  });

  test('blank schedule has the seven default periods', () {
    expect(Schedule.blank().periods.length, defaultTimerPeriods.length);
  });
}
