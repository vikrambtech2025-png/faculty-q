import 'package:timezone/timezone.dart' as tz;

/// Access rules for the editable Timetable/Period Timer feature.
/// Only faculty accounts may change period times, class details or alarms.
class TimetableAccess {
  const TimetableAccess._();

  static bool canEdit(String? role) => role == 'faculty';
}

/// One class alarm and its matching 5-minute reminder.
class TimetableAlarmSlot {
  final int startId;
  final int reminderId;
  final tz.TZDateTime start;
  final tz.TZDateTime reminder;

  const TimetableAlarmSlot({
    required this.startId,
    required this.reminderId,
    required this.start,
    required this.reminder,
  });
}

/// Pure, testable scheduling rules used by [AlarmService].
///
/// Keeping the date math separate from the plugin lets the weekly interval and
/// 5-minute reminder offset be verified without a device.
class TimetableAlarmPlanner {
  const TimetableAlarmPlanner._();

  /// Blank timetable slots must never create phantom alarms.
  static bool hasClass(String subject) => subject.trim().isNotEmpty;

  static int startId(int dayIndex, int period) =>
      ((dayIndex + 1) * 10000) + period;

  static int reminderId(int dayIndex, int period) =>
      startId(dayIndex, period) + 5000000;

  /// Next occurrence of [weekday] at [hour]:[minute], strictly after [now].
  /// [weekday] uses Dart conventions (Monday = 1 ... Sunday = 7).
  static tz.TZDateTime nextWeekly(
    tz.TZDateTime now,
    int weekday,
    int hour,
    int minute,
  ) {
    var next = tz.TZDateTime(tz.local, now.year, now.month, now.day, hour, minute);
    while (next.weekday != weekday) {
      next = next.add(const Duration(days: 1));
    }
    if (!next.isAfter(now)) {
      next = next.add(const Duration(days: 7));
    }
    return next;
  }

  static TimetableAlarmSlot plan({
    required tz.TZDateTime now,
    required int dayIndex,
    required int weekday,
    required int period,
    required int hour,
    required int minute,
  }) {
    final start = nextWeekly(now, weekday, hour, minute);
    return TimetableAlarmSlot(
      startId: startId(dayIndex, period),
      reminderId: reminderId(dayIndex, period),
      start: start,
      reminder: start.subtract(const Duration(minutes: 5)),
    );
  }
}
