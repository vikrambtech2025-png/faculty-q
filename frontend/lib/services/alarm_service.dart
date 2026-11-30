import 'package:flutter_local_notifications/flutter_local_notifications.dart';
import 'package:timezone/data/latest_all.dart' as tzdata;
import 'package:timezone/timezone.dart' as tz;
import 'package:flutter_timezone/flutter_timezone.dart';
import '../models/period_timer_schedule.dart';
import 'timetable_alarm_planner.dart';

class AlarmService {
  final FlutterLocalNotificationsPlugin _plugin = FlutterLocalNotificationsPlugin();
  bool _initialized = false;

  Future<void> init() async {
    if (_initialized) return;
    tzdata.initializeTimeZones();
    final tzInfo = await FlutterTimezone.getLocalTimezone();
    tz.setLocalLocation(tz.getLocation(tzInfo.identifier));

    const androidSettings = AndroidInitializationSettings('@mipmap/ic_launcher');
    const iosSettings = DarwinInitializationSettings();
    await _plugin.initialize(
      InitializationSettings(android: androidSettings, iOS: iosSettings),
    );

    // One max-importance buzzer channel is used for both the class-start alarm
    // and the 5-minute reminder, matching the standalone Period Timer app.
    const channel = AndroidNotificationChannel(
      'period-alarms-v4',
      'Period Alarms',
      description: 'Buzzer alarms for period starts and 5-minute reminders',
      importance: Importance.max,
      sound: RawResourceAndroidNotificationSound('buzzer'),
      playSound: true,
      enableVibration: true,
    );
    await _plugin
        .resolvePlatformSpecificImplementation<AndroidFlutterLocalNotificationsPlugin>()
        ?.createNotificationChannel(channel);
    _initialized = true;
  }

  Future<bool> requestPermission() async {
    final android = _plugin.resolvePlatformSpecificImplementation<AndroidFlutterLocalNotificationsPlugin>();
    final granted = await android?.requestNotificationsPermission();
    return granted ?? true;
  }

  Future<void> requestExactAlarm() async {
    final android = _plugin.resolvePlatformSpecificImplementation<AndroidFlutterLocalNotificationsPlugin>();
    await android?.requestExactAlarmsPermission();
  }

  Future<bool> isExactAlarmGranted() async {
    final android = _plugin.resolvePlatformSpecificImplementation<AndroidFlutterLocalNotificationsPlugin>();
    return await android?.canScheduleExactNotifications() ?? false;
  }

  NotificationDetails _buzzerDetails() => NotificationDetails(
        android: AndroidNotificationDetails(
          'period-alarms-v4',
          'Period Alarms',
          channelDescription: 'Buzzer alarms for period starts and 5-minute reminders',
          importance: Importance.max,
          priority: Priority.high,
          sound: RawResourceAndroidNotificationSound('buzzer'),
          playSound: true,
          enableVibration: true,
          fullScreenIntent: false,
        ),
        iOS: const DarwinNotificationDetails(sound: 'buzzer.wav'),
      );

  /// Schedule alarms from Faculty Q week timetable data.
  /// weekData: { "0": [entries...], "1": [entries...], ... }
  /// Each entry: { period, start, end, subject, faculty, classroom }
  Future<int> scheduleFromWeekData(Map<String, dynamic> weekData) async {
    await init();
    await _plugin.cancelAll();
    int count = 0;
    final now = tz.TZDateTime.now(tz.local);
    final details = _buzzerDetails();

    for (int day = 0; day < 6; day++) {
      final weekday = day + 1; // DateTime.monday == 1
      final entries = (weekData['$day'] as List?) ?? (weekData[day.toString()] as List?) ?? [];
      for (var entry in entries) {
        final start = (entry['start'] ?? '').toString().trim();
        final subject = (entry['subject'] ?? '').toString().trim();
        if (!TimetableAlarmPlanner.hasClass(subject)) continue;
        final hm = start.split(':');
        if (hm.length != 2) continue;
        final h = int.tryParse(hm[0]);
        final m = int.tryParse(hm[1]);
        if (h == null || m == null || h < 0 || h > 23 || m < 0 || m > 59) {
          continue;
        }
        final period = (entry['period'] is int)
            ? entry['period'] as int
            : int.tryParse('${entry['period']}') ?? 0;
        final plan = TimetableAlarmPlanner.plan(
          now: now,
          dayIndex: day,
          weekday: weekday,
          period: period,
          hour: h,
          minute: m,
        );

        await _plugin.zonedSchedule(
          plan.startId,
          'Period $period: $subject',
          'You have class now - $start',
          plan.start,
          details,
          androidScheduleMode: AndroidScheduleMode.exactAllowWhileIdle,
          matchDateTimeComponents: DateTimeComponents.dayOfWeekAndTime,
        );
        count++;

        if (plan.reminder.isAfter(now)) {
          await _plugin.zonedSchedule(
            plan.reminderId,
            'Period $period: $subject',
            'You have class in 5 min - $start',
            plan.reminder,
            details,
            androidScheduleMode: AndroidScheduleMode.exactAllowWhileIdle,
            matchDateTimeComponents: DateTimeComponents.dayOfWeekAndTime,
          );
          count++;
        }
      }
    }
    return count;
  }

  /// Schedule the Period Timer feature's alarms exactly like the standalone
  /// Period Timer app: a buzzer at every class start plus a buzzer reminder 5
  /// minutes before. Both are exact and repeat every week at the same
  /// day/time, so they work fully offline.
  ///
  /// A day that has its own class time keeps that time instead of the global
  /// period time. Blank timetable slots are skipped.
  Future<int> scheduleTimerSchedule(Schedule schedule) async {
    await init();
    await _plugin.cancelAll();
    int count = 0;
    final now = tz.TZDateTime.now(tz.local);
    final details = _buzzerDetails();

    for (var dayIndex = 0; dayIndex < timerDays.length; dayIndex++) {
      final day = timerDays[dayIndex];
      final weekday = dayIndex + 1; // DateTime.monday == 1
      final entries = schedule.timetable[day] ?? [];

      for (var i = 0; i < schedule.periods.length; i++) {
        final pt = schedule.periods[i];
        final entry = (i < entries.length) ? entries[i] : null;
        final time = (entry != null && entry.hasCustomTime) ? entry.time : pt.time;
        final parts = time.split('-');
        if (parts.length < 2) continue;
        final hm = parts[0].trim().split(':');
        if (hm.length != 2) continue;
        final h = int.tryParse(hm[0]);
        final m = int.tryParse(hm[1]);
        if (h == null || m == null || h < 0 || h > 23 || m < 0 || m > 59) {
          continue;
        }

        final subject = (entry?.subject ?? '').trim();
        // Faculty Q timetables contain empty slots; don't ring for a period
        // that has no class scheduled on this day.
        if (!TimetableAlarmPlanner.hasClass(subject)) continue;
        final name = pt.name.isEmpty ? 'Period ${pt.period}' : pt.name;
        final plan = TimetableAlarmPlanner.plan(
          now: now,
          dayIndex: dayIndex,
          weekday: weekday,
          period: pt.period,
          hour: h,
          minute: m,
        );

        await _plugin.zonedSchedule(
          plan.startId,
          'Period ${pt.period}: $name',
          '$day - $subject - $time',
          plan.start,
          details,
          androidScheduleMode: AndroidScheduleMode.exactAllowWhileIdle,
          matchDateTimeComponents: DateTimeComponents.dayOfWeekAndTime,
        );
        count++;

        if (plan.reminder.isAfter(now)) {
          await _plugin.zonedSchedule(
            plan.reminderId,
            'Period ${pt.period}: $name',
            'You have class in 5 min - $subject',
            plan.reminder,
            details,
            androidScheduleMode: AndroidScheduleMode.exactAllowWhileIdle,
            matchDateTimeComponents: DateTimeComponents.dayOfWeekAndTime,
          );
          count++;
        }
      }
    }
    return count;
  }

  Future<void> cancelAll() async {
    await init();
    await _plugin.cancelAll();
  }
}
