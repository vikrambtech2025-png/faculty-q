import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:timezone/data/latest_all.dart' as tzdata;
import 'package:timezone/timezone.dart' as tz;

import 'package:frontend/models/period_timer_schedule.dart';
import 'package:frontend/screens/timetable_screen.dart';
import 'package:frontend/services/alarm_service.dart';
import 'package:frontend/services/api_service.dart';
import 'package:frontend/services/timetable_alarm_planner.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() {
    tzdata.initializeTimeZones();
    tz.setLocalLocation(tz.getLocation('UTC'));
  });

  group('faculty-only editing', () {
    test('faculty can edit, student and admin cannot', () {
      expect(TimetableAccess.canEdit('faculty'), isTrue);
      expect(TimetableAccess.canEdit('student'), isFalse);
      expect(TimetableAccess.canEdit('admin'), isFalse);
      expect(TimetableAccess.canEdit(null), isFalse);
    });
  });

  group('class alarm rules', () {
    test('only real classes receive alarms', () {
      expect(TimetableAlarmPlanner.hasClass(' Mathematics '), isTrue);
      expect(TimetableAlarmPlanner.hasClass('   '), isFalse);
      expect(TimetableAlarmPlanner.hasClass(''), isFalse);
    });

    test('alarm repeats weekly on the requested weekday and time', () {
      // 2026-11-30 is a Monday.
      final now = tz.TZDateTime(tz.local, 2026, 11, 30, 10, 0);
      final plan = TimetableAlarmPlanner.plan(
        now: now,
        dayIndex: 1, // Tuesday
        weekday: DateTime.tuesday,
        period: 4,
        hour: 9,
        minute: 45,
      );

      expect(plan.start.isAfter(now), isTrue);
      expect(plan.start.weekday, DateTime.tuesday);
      expect(plan.start.hour, 9);
      expect(plan.start.minute, 45);
      expect(plan.start.isBefore(now.add(const Duration(days: 8))), isTrue);
    });

    test('a period that already passed rolls to the next week', () {
      final now = tz.TZDateTime(tz.local, 2026, 11, 30, 10, 0);
      final plan = TimetableAlarmPlanner.plan(
        now: now,
        dayIndex: 0, // Monday
        weekday: DateTime.monday,
        period: 1,
        hour: 9,
        minute: 0,
      );

      expect(plan.start.isAfter(now), isTrue);
      expect(plan.start.weekday, DateTime.monday);
      expect(plan.start.hour, 9);
      expect(plan.start.minute, 0);
      expect(plan.start.isBefore(now.add(const Duration(days: 8))), isTrue);
    });

    test('reminder fires exactly 5 minutes before the class alarm', () {
      final now = tz.TZDateTime(tz.local, 2026, 11, 30, 10, 0);
      final plan = TimetableAlarmPlanner.plan(
        now: now,
        dayIndex: 2, // Wednesday
        weekday: DateTime.wednesday,
        period: 6,
        hour: 14,
        minute: 15,
      );

      expect(plan.start.difference(plan.reminder), const Duration(minutes: 5));
      expect(plan.reminder.isAfter(now), isTrue);
    });

    test('every day/period pair gets a unique start and reminder id', () {
      final ids = <int>{};
      for (var day = 0; day < 6; day++) {
        for (var period = 1; period <= 20; period++) {
          ids.add(TimetableAlarmPlanner.startId(day, period));
          ids.add(TimetableAlarmPlanner.reminderId(day, period));
        }
      }
      expect(ids.length, 6 * 20 * 2);
    });
  });

  group('timetable role UI', () {
    testWidgets('faculty sees Edit Periods and Schedule Alarms', (tester) async {
      SharedPreferences.setMockInitialValues({
        '@facultyq_alarm_perm_prompted': true,
      });
      await tester.pumpWidget(MaterialApp(
        home: TimetableScreen(
          api: FakeApiService(),
          role: 'faculty',
          email: 'faculty@college.edu',
          alarmService: FakeAlarmService(),
        ),
      ));
      await tester.pumpAndSettle();

      expect(find.text('Edit Periods'), findsOneWidget);
      expect(find.text('Schedule Alarms'), findsOneWidget);
    });

    testWidgets('student gets a read-only timetable', (tester) async {
      SharedPreferences.setMockInitialValues({});
      await tester.pumpWidget(MaterialApp(
        home: TimetableScreen(
          api: FakeApiService(),
          role: 'student',
          email: 'student@college.edu',
          alarmService: FakeAlarmService(),
        ),
      ));
      await tester.pumpAndSettle();

      expect(find.text('Edit Periods'), findsNothing);
      expect(find.text('Schedule Alarms'), findsNothing);
      expect(find.textContaining('View only'), findsWidgets);
    });
  });
}

class FakeApiService extends ApiService {
  @override
  Future<Map<String, dynamic>> getWeekTimetable() async => <String, dynamic>{};
}

class FakeAlarmService extends AlarmService {
  @override
  Future<void> init() async {}

  @override
  Future<bool> requestPermission() async => true;

  @override
  Future<void> requestExactAlarm() async {}

  @override
  Future<int> scheduleTimerSchedule(Schedule schedule) async => 0;
}
