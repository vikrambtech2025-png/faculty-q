import 'package:flutter_local_notifications/flutter_local_notifications.dart';
import 'package:timezone/data/latest_all.dart' as tzdata;
import 'package:timezone/timezone.dart' as tz;
import 'package:flutter_timezone/flutter_timezone.dart';
import '../models/period_timer_schedule.dart';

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

    const channel = AndroidNotificationChannel(
      'period-alarms-v4',
      'Period Alarms',
      description: 'Buzzer alarms for period starts',
      importance: Importance.max,
      sound: RawResourceAndroidNotificationSound('buzzer'),
      playSound: true,
      enableVibration: true,
    );
    await _plugin
        .resolvePlatformSpecificImplementation<AndroidFlutterLocalNotificationsPlugin>()
        ?.createNotificationChannel(channel);

    const reminderChannel = AndroidNotificationChannel(
      'period-reminders',
      'Period Reminders',
      description: 'Silent 5-minute reminders before periods',
      importance: Importance.defaultImportance,
      playSound: false,
      enableVibration: false,
    );
    await _plugin
        .resolvePlatformSpecificImplementation<AndroidFlutterLocalNotificationsPlugin>()
        ?.createNotificationChannel(reminderChannel);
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

  /// Schedule alarms from Faculty Q week timetable data.
  /// weekData: { "0": [entries...], "1": [entries...], ... }
  /// Each entry: { period, start, end, subject, faculty, classroom }
  Future<int> scheduleFromWeekData(Map<String, dynamic> weekData) async {
    await init();
    await _plugin.cancelAll();
    int count = 0;
    const dayToWeekday = {
      0: DateTime.monday,
      1: DateTime.tuesday,
      2: DateTime.wednesday,
      3: DateTime.thursday,
      4: DateTime.friday,
      5: DateTime.saturday,
    };
    for (int day = 0; day < 6; day++) {
      final weekday = dayToWeekday[day]!;
      final entries = (weekData['$day'] as List?) ?? (weekData[day.toString()] as List?) ?? [];
      for (var entry in entries) {
        final start = (entry['start'] ?? '').toString().trim();
        final hm = start.split(':');
        if (hm.length != 2) continue;
        final h = int.tryParse(hm[0]);
        final m = int.tryParse(hm[1]);
        if (h == null || m == null) continue;
        final subject = (entry['subject'] ?? '').toString().trim();
        final period = (entry['period'] is int) ? entry['period'] as int : int.tryParse('${entry['period']}') ?? 0;
        final now = tz.TZDateTime.now(tz.local);
        var scheduled = tz.TZDateTime(tz.local, now.year, now.month, now.day, h, m);
        while (scheduled.weekday != weekday) {
          scheduled = scheduled.add(const Duration(days: 1));
        }
        if (scheduled.isBefore(now)) {
          scheduled = scheduled.add(const Duration(days: 7));
        }
        // Period start alarm (buzzer)
        await _plugin.zonedSchedule(
          (day * 100 + period),
          'Period $period: $subject',
          'You have class now',
          scheduled,
          NotificationDetails(
            android: AndroidNotificationDetails(
              'period-alarms-v4',
              'Period Alarms',
              channelDescription: 'Buzzer alarms for period starts',
              importance: Importance.max,
              priority: Priority.high,
              sound: RawResourceAndroidNotificationSound('buzzer'),
              playSound: true,
              enableVibration: true,
              fullScreenIntent: false,
            ),
            iOS: const DarwinNotificationDetails(sound: 'buzzer.wav'),
          ),
          androidScheduleMode: AndroidScheduleMode.exactAllowWhileIdle,
          matchDateTimeComponents: DateTimeComponents.dayOfWeekAndTime,
        );
        count++;
        // 5-min-before reminder (silent popup)
        final before5 = scheduled.subtract(const Duration(minutes: 5));
        if (before5.isAfter(now)) {
          await _plugin.zonedSchedule(
            (day * 100 + period) + 100000,
            'Period $period: $subject',
            'You have class in 5 min',
            before5,
            NotificationDetails(
              android: AndroidNotificationDetails(
                'period-reminders',
                'Period Reminders',
                channelDescription: 'Silent 5-minute reminders before periods',
                importance: Importance.defaultImportance,
                playSound: false,
                enableVibration: false,
              ),
              iOS: const DarwinNotificationDetails(),
            ),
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
  /// Period Timer app: a buzzer at every period start plus a 5-minute buzzer
  /// reminder. Both are exact, repeating weekly, and work fully offline.
  /// A day that has its own class time keeps that time instead of the global
  /// period time.
  Future<int> scheduleTimerSchedule(Schedule schedule) async {
    await init();
    await _plugin.cancelAll();
    int count = 0;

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
        if (h == null || m == null) continue;

        final subject = (entry?.subject ?? '').trim();
        // Faculty Q timetables contain empty slots; don't ring for a period
        // that has no class scheduled on this day.
        if (subject.isEmpty) continue;
        final name = pt.name.isEmpty ? 'Period ${pt.period}' : pt.name;
        final now = tz.TZDateTime.now(tz.local);
        var scheduled = tz.TZDateTime(tz.local, now.year, now.month, now.day, h, m);
        while (scheduled.weekday != weekday) {
          scheduled = scheduled.add(const Duration(days: 1));
        }
        if (scheduled.isBefore(now)) {
          scheduled = scheduled.add(const Duration(days: 7));
        }

        final id = (day.hashCode * 31 + pt.period) & 0x7fffffff;
        final details = NotificationDetails(
          android: AndroidNotificationDetails(
            'period-alarms-v4',
            'Period Alarms',
            channelDescription: 'Buzzer alarms for period starts',
            importance: Importance.max,
            priority: Priority.high,
            sound: RawResourceAndroidNotificationSound('buzzer'),
            playSound: true,
            enableVibration: true,
            fullScreenIntent: false,
          ),
          iOS: const DarwinNotificationDetails(sound: 'buzzer.wav'),
        );

        await _plugin.zonedSchedule(
          id,
          'Period ${pt.period}: $name',
          "$day - ${subject.isEmpty ? '' : subject} - $time",
          scheduled,
          details,
          androidScheduleMode: AndroidScheduleMode.exactAllowWhileIdle,
          matchDateTimeComponents: DateTimeComponents.dayOfWeekAndTime,
        );
        count++;

        final before5 = scheduled.subtract(const Duration(minutes: 5));
        if (before5.isAfter(tz.TZDateTime.now(tz.local))) {
          await _plugin.zonedSchedule(
            id + 100000,
            'Period ${pt.period}: $name',
            'You have class in 5 min',
            before5,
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