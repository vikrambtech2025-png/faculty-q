import 'package:flutter/material.dart';
import 'package:flutter_animate/flutter_animate.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../models/period_timer_schedule.dart';
import '../services/api_service.dart';
import '../services/alarm_service.dart';
import '../services/timetable_alarm_planner.dart';
import '../utils/responsive.dart';
import '../widgets/time_picker.dart';
import 'login_screen.dart';

/// Timetable page with the standalone Period Timer experience built in:
/// editable periods, day picker, buzzer alarms and the original week grid.
class TimetableScreen extends StatefulWidget {
  final ApiService api;
  final String? email;
  final String role;
  final AlarmService alarmService;

  TimetableScreen({
    super.key,
    required this.api,
    required this.role,
    this.email,
    AlarmService? alarmService,
  }) : alarmService = alarmService ?? AlarmService();

  @override
  State<TimetableScreen> createState() => _TimetableScreenState();
}

class _TimetableScreenState extends State<TimetableScreen> {
  AlarmService get _alarms => widget.alarmService;

  static const _legacyScheduleKey = '@facultyq_period_timer_schedule';
  static const _promptKey = '@facultyq_alarm_perm_prompted';
  static const List<String> dayNames = timerDays;

  bool get canEditSchedule => TimetableAccess.canEdit(widget.role);

  String get _scheduleKey =>
      '@facultyq_period_timer_schedule:${widget.email ?? widget.role}';

  Map<String, dynamic> weekData = {};
  Schedule? _schedule;
  bool loading = true;
  String error = '';
  String status = 'Initializing...';
  int scheduledCount = 0;

  // Period Timer UI state
  String selectedDay = 'Monday';
  bool showEditor = false;
  bool showWeekView = false;
  List<PeriodEntry> editPeriods = [];
  Map<String, List<TimetableEntry>> editTimetable = {};
  String editingDay = 'Monday';
  bool saving = false;

  Schedule get currentSchedule => _schedule ?? Schedule.blank();

  @override
  void initState() {
    super.initState();
    _init();
  }

  Future<void> _init() async {
    try {
      weekData = await widget.api.getWeekTimetable();
      final prefs = await SharedPreferences.getInstance();
      Schedule? saved;
      final raw = prefs.getString(_scheduleKey);
      if (raw != null && raw.isNotEmpty) {
        try {
          saved = Schedule.fromJsonString(raw);
        } catch (_) {
          saved = null;
        }
      }
      if (saved == null) {
        // Migrate the pre-role global key once so a faculty member's existing
        // edits are kept without exposing them to other accounts.
        final legacy = prefs.getString(_legacyScheduleKey);
        if (legacy != null && legacy.isNotEmpty) {
          try {
            saved = Schedule.fromJsonString(legacy);
            await prefs.setString(_scheduleKey, legacy);
          } catch (_) {
            saved = null;
          }
        }
      }
      final s = saved ?? Schedule.fromWeekData(weekData);
      await prefs.setString(_scheduleKey, s.toJsonString());
      if (canEditSchedule) await _alarms.init();
      if (mounted) {
        setState(() {
          _schedule = s;
          status = canEditSchedule
              ? 'Ready - edit periods and schedule alarms'
              : 'View only - only faculty accounts can edit and schedule';
        });
      }
    } catch (e) {
      if (mounted) setState(() => error = e.toString());
    }
    if (mounted) setState(() => loading = false);
    if (canEditSchedule) await _ensureAlarmPermissions();
  }

  Future<void> _ensureAlarmPermissions() async {
    await _alarms.requestPermission();
    await _alarms.requestExactAlarm();
    final prefs = await SharedPreferences.getInstance();
    final prompted = prefs.getBool(_promptKey) ?? false;
    if (prompted || !mounted) return;
    await prefs.setBool(_promptKey, true);
    if (mounted) {
      showDialog(
        context: context,
        builder: (_) => AlertDialog(
          title: const Text('Alarm permission needed'),
          content: const Text(
            'For alarms to fire on time:\n\n'
            '1. Tap "Open settings" and enable "Alarms & reminders" for this app.\n'
            '2. Also disable battery optimization for this app.\n\n'
            'Without these, alarms may be delayed or skipped by Android.',
          ),
          actions: [
            TextButton(
                onPressed: () => Navigator.pop(context),
                child: const Text('Later')),
            TextButton(
                onPressed: () {
                  Navigator.pop(context);
                  _alarms.requestExactAlarm();
                },
                child: const Text('Open settings')),
          ],
        ),
      );
    }
  }

  /// Re-fetch from the server and replace the local editable copy.
  /// Faculty accounts only.
  Future<void> _syncFromServer() async {
    if (!canEditSchedule) {
      _readOnlyNotice();
      return;
    }
    setState(() => loading = true);
    try {
      weekData = await widget.api.getWeekTimetable();
      final s = Schedule.fromWeekData(weekData);
      final prefs = await SharedPreferences.getInstance();
      await prefs.setString(_scheduleKey, s.toJsonString());
      if (mounted) {
        setState(() {
          _schedule = s;
          error = '';
          status = 'Synced from server - review and schedule alarms';
        });
        ScaffoldMessenger.of(context).showSnackBar(
            const SnackBar(content: Text('Timetable synced from server')));
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(SnackBar(
            content: Text('Could not sync: $e'), backgroundColor: Colors.red));
      }
    } finally {
      if (mounted) setState(() => loading = false);
    }
  }

  Future<void> _scheduleAll() async {
    if (!canEditSchedule) {
      _readOnlyNotice();
      return;
    }
    setState(() => saving = true);
    try {
      final count = await _alarms.scheduleTimerSchedule(currentSchedule);
      if (mounted) {
        setState(() {
          scheduledCount = count;
          status = 'Scheduled $count period alarms';
          saving = false;
        });
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text('Scheduled $count alarms')));
      }
    } catch (e) {
      if (mounted) {
        setState(() => saving = false);
        ScaffoldMessenger.of(context).showSnackBar(SnackBar(
            content: Text('Could not schedule alarms: $e'),
            backgroundColor: Colors.red));
      }
    }
  }

  Future<void> _signOut() async {
    await widget.api.clearToken();
    if (!mounted) return;
    Navigator.pushReplacement(
        context, MaterialPageRoute(builder: (_) => const LoginScreen()));
  }

  void _openEditor() {
    if (!canEditSchedule) {
      _readOnlyNotice();
      return;
    }
    final s = currentSchedule;
    editPeriods = s.periods
        .map((p) => PeriodEntry(period: p.period, time: p.time, name: p.name))
        .toList();
    editTimetable = {};
    for (final d in timerDays) {
      editTimetable[d] = (s.timetable[d] ?? [])
          .map((e) => TimetableEntry(
                period: e.period,
                subject: e.subject,
                faculty: e.faculty,
                start: e.start,
                end: e.end,
              ))
          .toList();
    }
    editingDay = 'Monday';
    setState(() => showEditor = true);
  }

  void _closeEditor() => setState(() => showEditor = false);

  void _addPeriod() {
    final next = editPeriods.length + 1;
    editPeriods.add(PeriodEntry(period: next, time: '09:00-09:45', name: 'Period $next'));
    for (final d in timerDays) {
      editTimetable[d] = editTimetable[d] ?? [];
      editTimetable[d]!.add(TimetableEntry(period: next));
    }
    setState(() {});
  }

  void _removePeriod(int index) {
    editPeriods.removeAt(index);
    for (final d in timerDays) {
      if (editTimetable[d] != null && index < editTimetable[d]!.length) {
        editTimetable[d]!.removeAt(index);
      }
    }
    for (var i = 0; i < editPeriods.length; i++) {
      editPeriods[i].period = i + 1;
    }
    for (final d in timerDays) {
      final list = editTimetable[d];
      if (list != null) {
        for (var i = 0; i < list.length; i++) {
          list[i].period = i + 1;
        }
      }
    }
    setState(() {});
  }

  Future<void> _saveAndReschedule() async {
    if (!canEditSchedule) {
      _readOnlyNotice();
      return;
    }
    for (final p in editPeriods) {
      final parts = p.time.split('-');
      if (parts.length != 2) {
        _alert('Invalid Time', 'Period ${p.period} has invalid time format.');
        return;
      }
    }
    setState(() => saving = true);

    final old = currentSchedule;
    final changed = <int>{};
    for (var i = 0; i < editPeriods.length; i++) {
      final oldTime = i < old.periods.length ? old.periods[i].time : '';
      if (editPeriods[i].time != oldTime) changed.add(i);
    }

    final updated = Schedule(
      periods: List.generate(
        editPeriods.length,
        (i) => PeriodEntry(
            period: i + 1, time: editPeriods[i].time, name: editPeriods[i].name),
      ),
      timetable: {},
    );
    for (final d in timerDays) {
      final src = editTimetable[d] ?? [];
      final rows = <TimetableEntry>[];
      for (var i = 0; i < updated.periods.length; i++) {
        final e = (i < src.length) ? src[i] : TimetableEntry(period: i + 1);
        final keepOverride = !changed.contains(i) && e.hasCustomTime;
        rows.add(TimetableEntry(
          period: i + 1,
          subject: e.subject,
          faculty: e.faculty,
          start: keepOverride ? e.start : null,
          end: keepOverride ? e.end : null,
        ));
      }
      updated.timetable[d] = rows;
    }

    try {
      final prefs = await SharedPreferences.getInstance();
      await prefs.setString(_scheduleKey, updated.toJsonString());
      final n = await _alarms.scheduleTimerSchedule(updated);
      if (mounted) {
        setState(() {
          _schedule = updated;
          scheduledCount = n;
          status = 'Scheduled $n period alarms';
          saving = false;
          showEditor = false;
        });
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text('Scheduled $n alarms')));
      }
    } catch (e) {
      if (mounted) {
        setState(() => saving = false);
        ScaffoldMessenger.of(context).showSnackBar(SnackBar(
            content: Text('Could not save alarms: $e'),
            backgroundColor: Colors.red));
      }
    }
  }

  void _readOnlyNotice() {
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(const SnackBar(
      content: Text('Only faculty accounts can edit or schedule the timetable'),
    ));
  }

  void _alert(String title, String message) {
    showDialog(
      context: context,
      builder: (_) => AlertDialog(
        title: Text(title),
        content: Text(message),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context), child: const Text('OK'))
        ],
      ),
    );
  }

  String _formatRange(String time) {
    final parts = time.split('-');
    if (parts.length != 2) return time;
    return '${_to12(parts[0].trim())} - ${_to12(parts[1].trim())}';
  }

  String _to12(String t) {
    final hm = t.split(':');
    if (hm.length != 2) return t;
    final h = int.tryParse(hm[0]) ?? 0;
    final m = int.tryParse(hm[1]) ?? 0;
    final period = h >= 12 ? 'PM' : 'AM';
    var hh = h % 12;
    if (hh == 0) hh = 12;
    return '$hh:${m.toString().padLeft(2, '0')} $period';
  }

  @override
  Widget build(BuildContext context) {
    final appBar = AppBar(
      title: const Text('Timetable'),
      backgroundColor: const Color(0xFF1E3A5F),
      foregroundColor: Colors.white,
      actions: [
        IconButton(
          icon: const Icon(Icons.refresh),
          tooltip: canEditSchedule ? 'Sync from server' : 'Faculty only',
          onPressed: canEditSchedule ? _syncFromServer : null,
        ),
        IconButton(
          icon: Icon(showWeekView ? Icons.timer : Icons.view_week),
          tooltip: showWeekView ? 'Period timer' : 'Week view',
          onPressed: () => setState(() => showWeekView = !showWeekView),
        ),
      ],
    );

    if (loading) {
      return Scaffold(
          appBar: appBar,
          body: const Center(child: CircularProgressIndicator()));
    }
    if (error.isNotEmpty && _schedule == null) {
      return Scaffold(
        appBar: appBar,
        body: Center(
          child: Padding(
            padding: const EdgeInsets.all(24),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Text(error, textAlign: TextAlign.center,
                    style: const TextStyle(color: Colors.red)),
                const SizedBox(height: 16),
                ElevatedButton(
                    onPressed: _syncFromServer, child: const Text('Retry')),
              ],
            ),
          ),
        ),
      );
    }

    final isSmall = MediaQuery.of(context).size.width < 360;
    final titleSize = isSmall ? 18.0 : 22.0;
    return Scaffold(
      appBar: appBar,
      body: SafeArea(
        child: showWeekView ? _weekView() : _timerView(titleSize),
      ),
    );
  }

  /// The exact Period Timer screen, embedded in Faculty Q.
  Widget _timerView(double titleSize) {
    final schedule = currentSchedule;
    return Stack(
      children: [
        Column(
          children: [
            Expanded(
              child: SingleChildScrollView(
                padding: EdgeInsets.all(R.pad(context)),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    Text('Period Timer — Timetable',
                        style: TextStyle(fontSize: titleSize, fontWeight: FontWeight.bold),
                        textAlign: TextAlign.center),
                    const SizedBox(height: 4),
                    Text(status,
                        style: const TextStyle(color: Colors.grey),
                        textAlign: TextAlign.center),
                    const SizedBox(height: 10),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
                      decoration: BoxDecoration(
                          color: Colors.grey.shade200,
                          borderRadius: BorderRadius.circular(8)),
                      child: Row(
                        children: [
                          Expanded(
                            child: Text('Signed in: ${widget.email ?? ''}',
                                style: const TextStyle(
                                    fontWeight: FontWeight.w600, fontSize: 13),
                                overflow: TextOverflow.ellipsis),
                          ),
                          ElevatedButton(
                            style: ElevatedButton.styleFrom(
                                backgroundColor: Colors.black,
                                foregroundColor: Colors.white,
                                padding: const EdgeInsets.symmetric(
                                    horizontal: 12, vertical: 6)),
                            onPressed: _signOut,
                            child: const Text('Sign out',
                                style: TextStyle(
                                    fontWeight: FontWeight.bold, fontSize: 12)),
                          ),
                        ],
                      ),
                    ).animate().fadeIn(),
                    const SizedBox(height: 10),
                    SingleChildScrollView(
                      scrollDirection: Axis.horizontal,
                      child: Row(
                        children: timerDays.map((d) {
                          final active = selectedDay == d;
                          return Padding(
                            padding: const EdgeInsets.only(right: 6),
                            child: InkWell(
                              onTap: () => setState(() => selectedDay = d),
                              child: Container(
                                padding: const EdgeInsets.symmetric(
                                    horizontal: 12, vertical: 8),
                                decoration: BoxDecoration(
                                    color: active ? Colors.blue : Colors.grey.shade200,
                                    borderRadius: BorderRadius.circular(16)),
                                child: Text(
                                  d.substring(0, 3),
                                  style: TextStyle(
                                      color: active ? Colors.white : Colors.black87,
                                      fontWeight: FontWeight.w600,
                                      fontSize: 12),
                                ),
                              ),
                            ),
                          );
                        }).toList(),
                      ),
                    ),
                    const SizedBox(height: 10),
                    Card(
                      child: Padding(
                        padding: EdgeInsets.all(R.pad(context)),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(selectedDay,
                                style: const TextStyle(
                                    fontSize: 18, fontWeight: FontWeight.bold)),
                            const SizedBox(height: 8),
                            ...schedule.periods.asMap().entries.map((e) {
                              final idx = e.key;
                              final p = e.value;
                              final dayEntries = schedule.timetable[selectedDay] ?? [];
                              final entry = idx < dayEntries.length
                                  ? dayEntries[idx]
                                  : TimetableEntry(period: p.period);
                              return Padding(
                                padding: const EdgeInsets.only(bottom: 8),
                                child: Row(
                                  children: [
                                    Container(
                                      width: 28,
                                      height: 28,
                                      decoration: BoxDecoration(
                                          color: Colors.blue,
                                          borderRadius: BorderRadius.circular(14)),
                                      child: Center(
                                        child: Text('${p.period}',
                                            style: const TextStyle(
                                                color: Colors.white,
                                                fontWeight: FontWeight.bold,
                                                fontSize: 12)),
                                      ),
                                    ),
                                    const SizedBox(width: 8),
                                    Expanded(
                                      child: Column(
                                        crossAxisAlignment: CrossAxisAlignment.start,
                                        children: [
                                          Text(
                                              p.name.isEmpty
                                                  ? 'Period ${p.period}'
                                                  : p.name,
                                              style: const TextStyle(
                                                  fontWeight: FontWeight.w600)),
                                          Text(_formatRange(p.time),
                                              style: const TextStyle(
                                                  fontSize: 12, color: Colors.grey)),
                                        ],
                                      ),
                                    ),
                                    Column(
                                      crossAxisAlignment: CrossAxisAlignment.end,
                                      children: [
                                        Text(entry.subject,
                                            style: const TextStyle(
                                                fontSize: 12, color: Colors.black)),
                                        Text(entry.faculty,
                                            style: TextStyle(
                                                fontSize: 11,
                                                color: Colors.grey.shade700)),
                                        if (entry.hasCustomTime && entry.time != p.time)
                                          Text('Class: ${_formatRange(entry.time)}',
                                              style: const TextStyle(
                                                  fontSize: 10,
                                                  color: Colors.orange)),
                                      ],
                                    ),
                                  ],
                                ),
                              );
                            }),
                          ],
                        ),
                      ),
                    ).animate().fadeIn(),
                    const SizedBox(height: 8),
                    Text('Scheduled: $scheduledCount alarms',
                        textAlign: TextAlign.center,
                        style: const TextStyle(color: Colors.grey)),
                  ],
                ),
              ),
            ),
            Container(
              padding: EdgeInsets.all(R.gap(context)),
              decoration: const BoxDecoration(
                color: Colors.white,
                boxShadow: [
                  BoxShadow(
                      color: Colors.black12,
                      blurRadius: 4,
                      offset: Offset(0, -2))
                ],
              ),
              child: canEditSchedule
                  ? Row(
                      children: [
                        Expanded(
                          child: _bottomBtn(
                              'Edit Periods', 'Change times & names', _openEditor),
                        ),
                        const SizedBox(width: 8),
                        Expanded(
                          child: _bottomBtn('Schedule Alarms', 'Set buzzer alarms',
                              _scheduleAll,
                              disabled: saving),
                        ),
                      ],
                    )
                  : const Padding(
                      padding: EdgeInsets.symmetric(vertical: 14),
                      child: Text(
                        'View only - faculty accounts can edit periods and schedule alarms',
                        textAlign: TextAlign.center,
                        style: TextStyle(color: Colors.grey, fontSize: 12),
                      ),
                    ),
            ),
          ],
        ),
        if (showEditor) _editorModal(),
      ],
    );
  }

  Widget _bottomBtn(String label, String hint, VoidCallback onPressed,
      {bool disabled = false}) {
    return ElevatedButton(
      style: ElevatedButton.styleFrom(
          backgroundColor: Colors.black,
          foregroundColor: Colors.white,
          padding: const EdgeInsets.symmetric(vertical: 12),
          shape:
              RoundedRectangleBorder(borderRadius: BorderRadius.circular(10))),
      onPressed: disabled ? null : onPressed,
      child: Column(
        children: [
          Text(label,
              style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 15)),
          Text(hint,
              style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 11)),
        ],
      ),
    );
  }

  Widget _editorModal() {
    return Positioned.fill(
      child: Material(
        color: Colors.white,
        child: SafeArea(
          child: Column(
            children: [
              Padding(
                padding: const EdgeInsets.all(12),
                child: Row(
                  children: [
                    const Expanded(
                        child: Text('Edit Periods',
                            style: TextStyle(
                                fontSize: 18, fontWeight: FontWeight.bold))),
                    IconButton(onPressed: _closeEditor, icon: const Icon(Icons.close)),
                  ],
                ),
              ),
              SizedBox(
                height: 44,
                child: ListView(
                  scrollDirection: Axis.horizontal,
                  padding: const EdgeInsets.symmetric(horizontal: 12),
                  children: timerDays.map((d) {
                    final active = editingDay == d;
                    return Padding(
                      padding: const EdgeInsets.only(right: 6),
                      child: InkWell(
                        onTap: () => setState(() => editingDay = d),
                        child: Container(
                          padding: const EdgeInsets.symmetric(
                              horizontal: 12, vertical: 8),
                          decoration: BoxDecoration(
                              color: active ? Colors.blue : Colors.grey.shade200,
                              borderRadius: BorderRadius.circular(16)),
                          child: Text(
                            d.substring(0, 3),
                            style: TextStyle(
                                color: active ? Colors.white : Colors.black87,
                                fontWeight: FontWeight.w600,
                                fontSize: 12),
                          ),
                        ),
                      ),
                    );
                  }).toList(),
                ),
              ),
              Expanded(
                child: ListView(
                  padding: const EdgeInsets.all(12),
                  children: [
                    ...editPeriods.asMap().entries.map((e) {
                      final index = e.key;
                      final p = e.value;
                      final dayEntries = editTimetable[editingDay] ?? [];
                      final entry = index < dayEntries.length
                          ? dayEntries[index]
                          : TimetableEntry(period: index + 1);
                      return Card(
                        margin: const EdgeInsets.only(bottom: 12),
                        child: Padding(
                          padding: EdgeInsets.all(R.pad(context)),
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Row(
                                children: [
                                  Container(
                                    padding: const EdgeInsets.symmetric(
                                        horizontal: 8, vertical: 4),
                                    decoration: BoxDecoration(
                                        color: Colors.blue,
                                        borderRadius: BorderRadius.circular(8)),
                                    child: Text('P${index + 1}',
                                        style: const TextStyle(
                                            color: Colors.white,
                                            fontWeight: FontWeight.bold)),
                                  ),
                                  const Spacer(),
                                  IconButton(
                                      onPressed: () => _removePeriod(index),
                                      icon: const Icon(Icons.delete,
                                          color: Colors.red)),
                                ],
                              ),
                              const Text('Period Name',
                                  style: TextStyle(
                                      fontWeight: FontWeight.w600, fontSize: 13)),
                              const SizedBox(height: 4),
                              TextField(
                                controller: TextEditingController(text: p.name)
                                  ..selection = TextSelection.collapsed(
                                      offset: p.name.length),
                                onChanged: (v) => p.name = v,
                                decoration: const InputDecoration(
                                    border: OutlineInputBorder(),
                                    hintText: 'e.g., Period 1'),
                              ),
                              const SizedBox(height: 8),
                              const Text('Start Time',
                                  style: TextStyle(
                                      fontWeight: FontWeight.w600, fontSize: 13)),
                              TimePicker(
                                time24: p.time.split('-').first,
                                onChange: (t) {
                                  final end = p.time.split('-').length > 1
                                      ? p.time.split('-')[1]
                                      : '09:45';
                                  p.time = '$t-$end';
                                  setState(() {});
                                },
                              ),
                              const SizedBox(height: 8),
                              const Text('End Time',
                                  style: TextStyle(
                                      fontWeight: FontWeight.w600, fontSize: 13)),
                              TimePicker(
                                time24: p.time.split('-').length > 1
                                    ? p.time.split('-')[1]
                                    : '09:45',
                                onChange: (t) {
                                  final start = p.time.split('-').first;
                                  p.time = '$start-$t';
                                  setState(() {});
                                },
                              ),
                              Text(_formatRange(p.time),
                                  style: const TextStyle(
                                      color: Colors.grey, fontSize: 12)),
                              if (entry.hasCustomTime)
                                Text(
                                    'This day\'s class starts at ${_formatRange(entry.time)}',
                                    style: const TextStyle(
                                        color: Colors.orange, fontSize: 11)),
                              const SizedBox(height: 8),
                              Text('Subject ($editingDay)',
                                  style: const TextStyle(
                                      fontWeight: FontWeight.w600, fontSize: 13)),
                              const SizedBox(height: 4),
                              TextField(
                                controller: TextEditingController(text: entry.subject)
                                  ..selection = TextSelection.collapsed(
                                      offset: entry.subject.length),
                                onChanged: (v) => entry.subject = v,
                                decoration: const InputDecoration(
                                    border: OutlineInputBorder(),
                                    hintText: 'e.g., Mathematics'),
                              ),
                              const SizedBox(height: 8),
                              Text('Faculty ($editingDay)',
                                  style: const TextStyle(
                                      fontWeight: FontWeight.w600, fontSize: 13)),
                              const SizedBox(height: 4),
                              TextField(
                                controller: TextEditingController(text: entry.faculty)
                                  ..selection = TextSelection.collapsed(
                                      offset: entry.faculty.length),
                                onChanged: (v) => entry.faculty = v,
                                decoration: const InputDecoration(
                                    border: OutlineInputBorder(),
                                    hintText: 'e.g., Dr. Smith'),
                              ),
                            ],
                          ),
                        ),
                      );
                    }),
                    ElevatedButton(
                      style: ElevatedButton.styleFrom(
                          backgroundColor: Colors.green,
                          foregroundColor: Colors.white),
                      onPressed: _addPeriod,
                      child: const Text('+ Add Period'),
                    ),
                  ],
                ),
              ),
              Padding(
                padding: const EdgeInsets.all(12),
                child: Row(
                  children: [
                    Expanded(
                      child: ElevatedButton(
                        style: ElevatedButton.styleFrom(
                            backgroundColor: Colors.green,
                            foregroundColor: Colors.white,
                            padding: const EdgeInsets.symmetric(vertical: 14)),
                        onPressed: saving ? null : _saveAndReschedule,
                        child: Text(saving ? 'Saving...' : 'Save & Schedule',
                            style: const TextStyle(fontWeight: FontWeight.bold)),
                      ),
                    ),
                    const SizedBox(width: 10),
                    Expanded(
                      child: ElevatedButton(
                        style: ElevatedButton.styleFrom(
                            backgroundColor: Colors.grey,
                            foregroundColor: Colors.white,
                            padding: const EdgeInsets.symmetric(vertical: 14)),
                        onPressed: _closeEditor,
                        child: const Text('Cancel',
                            style: TextStyle(fontWeight: FontWeight.bold)),
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  /// Original Faculty Q week grid, kept as a toggle.
  Widget _weekView() {
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.all(8),
          child: Row(
            children: [
              if (canEditSchedule)
                ElevatedButton(
                  onPressed: _scheduleAll,
                  child: const Text('Schedule Alarms'),
                ),
              const SizedBox(width: 12),
              Text(
                canEditSchedule
                    ? 'Scheduled: $scheduledCount'
                    : 'View only - faculty accounts can schedule alarms',
                style: const TextStyle(color: Colors.grey),
              ),
            ],
          ),
        ),
        Expanded(
          child: SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: List.generate(timerDays.length, (dayIdx) {
                final entries = (weekData['$dayIdx'] as List?) ?? [];
                return Container(
                  width: 160,
                  margin: const EdgeInsets.all(4),
                  child: Column(
                    children: [
                      Container(
                        padding: const EdgeInsets.all(8),
                        color: const Color(0xFF1E3A5F),
                        child: Text(dayNames[dayIdx],
                            style: const TextStyle(
                                color: Colors.white, fontWeight: FontWeight.bold),
                            textAlign: TextAlign.center),
                      ),
                      ...entries.map((e) => Card(
                            margin: const EdgeInsets.symmetric(vertical: 2),
                            child: Padding(
                              padding: const EdgeInsets.all(8),
                              child: Column(
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: [
                                  Text('P${e['period']}: ${e['subject']}',
                                      style: const TextStyle(
                                          fontWeight: FontWeight.bold, fontSize: 12)),
                                  Text('${e['start']}-${e['end']}',
                                      style: const TextStyle(
                                          fontSize: 10, color: Colors.grey)),
                                  Text(e['faculty'] ?? '',
                                      style: const TextStyle(fontSize: 10)),
                                  if (e['classroom'] != null)
                                    Text('Room ${e['classroom']}',
                                        style: const TextStyle(
                                            fontSize: 10, color: Colors.blue)),
                                ],
                              ),
                            ),
                          ).animate().fadeIn(
                              delay: (50 * (entries.indexOf(e) + 1)).ms)),
                    ],
                  ),
                ).animate().fadeIn(delay: (100 * dayIdx).ms).slideX(begin: 0.1);
              }),
            ),
          ),
        ),
      ],
    );
  }
}
