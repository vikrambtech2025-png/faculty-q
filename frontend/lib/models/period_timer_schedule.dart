import 'dart:convert';

/// Editable, locally stored copy of the timetable used by the Period Timer
/// feature inside the Faculty Q Timetable page.
///
/// The data shape intentionally mirrors the standalone Period Timer app so the
/// UI, editor and alarm behaviour are identical.
const List<String> timerDays = [
  'Monday',
  'Tuesday',
  'Wednesday',
  'Thursday',
  'Friday',
  'Saturday',
];

class DefaultTimerPeriod {
  final int period;
  final String time;
  final String name;
  const DefaultTimerPeriod(this.period, this.time, this.name);
}

const List<DefaultTimerPeriod> defaultTimerPeriods = [
  DefaultTimerPeriod(1, '09:00-09:45', 'Period 1'),
  DefaultTimerPeriod(2, '09:45-10:35', 'Period 2'),
  DefaultTimerPeriod(3, '10:50-11:40', 'Period 3'),
  DefaultTimerPeriod(4, '11:40-12:30', 'Period 4'),
  DefaultTimerPeriod(5, '13:20-14:15', 'Period 5'),
  DefaultTimerPeriod(6, '14:15-15:10', 'Period 6'),
  DefaultTimerPeriod(7, '15:20-16:15', 'Period 7'),
];

class PeriodEntry {
  int period;
  String time;
  String name;

  PeriodEntry({required this.period, required this.time, required this.name});

  factory PeriodEntry.fromJson(Map<String, dynamic> j) => PeriodEntry(
        period: j['period'] ?? 0,
        time: j['time'] ?? '',
        name: j['name'] ?? '',
      );

  Map<String, dynamic> toJson() => {'period': period, 'time': time, 'name': name};
}

class TimetableEntry {
  int period;
  String subject;
  String faculty;

  /// Optional per-day override (Faculty Q timetable entries carry their own
  /// start/end times). Alarms prefer this over the global period time.
  String? start;
  String? end;

  TimetableEntry({
    required this.period,
    this.subject = '',
    this.faculty = '',
    this.start,
    this.end,
  });

  bool get hasCustomTime =>
      (start != null && start!.trim().isNotEmpty) &&
      (end != null && end!.trim().isNotEmpty);

  String get time => hasCustomTime ? '${start!.trim()}-${end!.trim()}' : '';

  factory TimetableEntry.fromJson(Map<String, dynamic> j) => TimetableEntry(
        period: j['period'] ?? 0,
        subject: j['subject'] ?? '',
        faculty: j['faculty'] ?? '',
        start: j['start'] as String?,
        end: j['end'] as String?,
      );

  Map<String, dynamic> toJson() => {
        'period': period,
        'subject': subject,
        'faculty': faculty,
        'start': start,
        'end': end,
      };
}

class Schedule {
  List<PeriodEntry> periods;
  Map<String, List<TimetableEntry>> timetable;

  Schedule({required this.periods, required this.timetable});

  factory Schedule.blank() {
    final periods = defaultTimerPeriods
        .map((p) => PeriodEntry(period: p.period, time: p.time, name: p.name))
        .toList();
    final timetable = <String, List<TimetableEntry>>{};
    for (final d in timerDays) {
      timetable[d] = periods.map((p) => TimetableEntry(period: p.period)).toList();
    }
    return Schedule(periods: periods, timetable: timetable);
  }

  factory Schedule.fromJson(Map<String, dynamic> j) {
    final periods = (j['periods'] as List? ?? [])
        .map((e) => PeriodEntry.fromJson(Map<String, dynamic>.from(e)))
        .toList();
    final tt = <String, List<TimetableEntry>>{};
    final src = (j['timetable'] as Map?) ?? {};
    for (final d in timerDays) {
      final arr = src[d] ?? src[d.toLowerCase()] ?? [];
      tt[d] = (arr as List)
          .map((e) => TimetableEntry.fromJson(Map<String, dynamic>.from(e)))
          .toList();
      while (tt[d]!.length < periods.length) {
        tt[d]!.add(TimetableEntry(period: tt[d]!.length + 1));
      }
      tt[d] = tt[d]!.take(periods.length).toList();
      for (var i = 0; i < tt[d]!.length; i++) {
        tt[d]![i].period = i + 1;
      }
    }
    if (periods.isEmpty) return Schedule.blank();
    return Schedule(periods: periods, timetable: tt);
  }

  /// Convert the Faculty Q `/api/timetables/week` payload into the Period Timer
  /// schedule shape. A period's global time is the most common start/end pair
  /// across the week; days that differ keep their own time as an override so
  /// alarms still fire at the correct class time.
  factory Schedule.fromWeekData(Map<String, dynamic> weekData) {
    final timesByPeriod = <int, List<String>>{};
    for (var day = 0; day < timerDays.length; day++) {
      final list = (weekData['$day'] as List?) ?? [];
      for (final e in list) {
        if (e is! Map) continue;
        final p = e['period'] is int
            ? e['period'] as int
            : int.tryParse('${e['period']}') ?? 0;
        final s = (e['start'] ?? '').toString().trim();
        final en = (e['end'] ?? '').toString().trim();
        if (p > 0 && s.isNotEmpty && en.isNotEmpty) {
          (timesByPeriod[p] ??= []).add('$s-$en');
        }
      }
    }
    if (timesByPeriod.isEmpty) return Schedule.blank();

    final chosen = <int, String>{};
    timesByPeriod.forEach((p, times) {
      final counts = <String, int>{};
      for (final t in times) {
        counts[t] = (counts[t] ?? 0) + 1;
      }
      var best = times.first;
      var bestCount = 0;
      counts.forEach((t, c) {
        if (c > bestCount) {
          best = t;
          bestCount = c;
        }
      });
      chosen[p] = best;
    });

    final numbers = chosen.keys.toList()..sort();
    final periods = numbers
        .map((p) => PeriodEntry(period: p, time: chosen[p]!, name: 'Period $p'))
        .toList();

    final tt = <String, List<TimetableEntry>>{};
    for (var day = 0; day < timerDays.length; day++) {
      final list = (weekData['$day'] as List?) ?? [];
      final rows = <TimetableEntry>[];
      for (final p in periods) {
        Map? match;
        for (final e in list) {
          if (e is! Map) continue;
          final ep = e['period'] is int
              ? e['period'] as int
              : int.tryParse('${e['period']}') ?? 0;
          if (ep == p.period) {
            match = e;
            break;
          }
        }
        final s = (match?['start'] ?? '').toString().trim();
        final en = (match?['end'] ?? '').toString().trim();
        rows.add(TimetableEntry(
          period: p.period,
          subject: (match?['subject'] ?? '').toString(),
          faculty: (match?['faculty'] ?? '').toString(),
          // Only keep an override when this day differs from the global period
          // time; otherwise the shared period time is enough.
          start: (s.isNotEmpty && '$s-$en' != p.time) ? s : null,
          end: (en.isNotEmpty && '$s-$en' != p.time) ? en : null,
        ));
      }
      tt[timerDays[day]] = rows;
    }
    return Schedule(periods: periods, timetable: tt);
  }

  Map<String, dynamic> toJson() => {
        'periods': periods.map((p) => p.toJson()).toList(),
        'timetable':
            timetable.map((k, v) => MapEntry(k, v.map((e) => e.toJson()).toList())),
      };

  String toJsonString() => jsonEncode(toJson());

  static Schedule fromJsonString(String s) => Schedule.fromJson(jsonDecode(s));
}
