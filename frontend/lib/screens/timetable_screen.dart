import 'package:flutter/material.dart';
import 'package:flutter_animate/flutter_animate.dart';
import '../services/api_service.dart';
import '../services/alarm_service.dart';

class TimetableScreen extends StatefulWidget {
  final ApiService api;
  const TimetableScreen({super.key, required this.api});
  @override
  State<TimetableScreen> createState() => _TimetableScreenState();
}

class _TimetableScreenState extends State<TimetableScreen> {
  Map<String, dynamic> weekData = {};
  bool loading = true;
  String error = '';
  int scheduledCount = 0;
  final _alarms = AlarmService();

  @override
  void initState() { super.initState(); _load(); }

  Future<void> _load() async {
    try {
      weekData = await widget.api.getWeekTimetable();
      await _alarms.init();
    } catch (e) { error = e.toString(); }
    setState(() => loading = false);
  }

  Future<void> _scheduleAlarms() async {
    try {
      final count = await _alarms.scheduleFromWeekData(weekData);
      setState(() => scheduledCount = count);
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Scheduled $count alarms')),
        );
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Could not schedule alarms: $e'), backgroundColor: Colors.red),
        );
      }
    }
  }

  void _openEditor() {
    _editEntries = List.from(weekData['$_editingDay'] ?? []);
    setState(() => _showEditor = true);
  }

  void _closeEditor() => setState(() => _showEditor = false);

  void _saveEditor() {
    weekData['$_editingDay'] = _editEntries;
    setState(() => _showEditor = false);
    ScaffoldMessenger.of(context).showSnackBar(
      const SnackBar(content: Text('Timetable updated. Tap "Schedule Alarms" to apply.')),
    );
  }

  int _editingDay = 0;
  List<dynamic> _editEntries = [];
  bool _showEditor = false;

  static const dayNames = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('Timetable'),
        backgroundColor: const Color(0xFF1E3A5F),
        foregroundColor: Colors.white,
        actions: [IconButton(icon: const Icon(Icons.refresh), onPressed: _load)],
      ),
      body: loading
          ? const Center(child: CircularProgressIndicator())
          : error.isNotEmpty
              ? Center(child: Text(error))
              : Column(
                  children: [
                    Padding(
                      padding: const EdgeInsets.all(8),
                      child: Row(
                        children: [
                          ElevatedButton(
                            onPressed: _scheduleAlarms,
                            child: const Text('Schedule Alarms'),
                          ),
                          const SizedBox(width: 12),
                          Text('Scheduled: $scheduledCount', style: const TextStyle(color: Colors.grey)),
                        ],
                      ),
                    ),
                    Expanded(
                      child: SingleChildScrollView(
                        scrollDirection: Axis.horizontal,
                        child: Row(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: List.generate(6, (dayIdx) {
                            final entries = (weekData['$dayIdx'] as List?) ?? [];
                            return Container(
                              width: 160,
                              margin: const EdgeInsets.all(4),
                              child: Column(
                                children: [
                                  Container(
                                    padding: const EdgeInsets.all(8),
                                    color: const Color(0xFF1E3A5F),
                                    child: Text(dayNames[dayIdx], style: const TextStyle(color: Colors.white, fontWeight: FontWeight.bold), textAlign: TextAlign.center),
                                  ),
                                  ...entries.map((e) => Card(
                                        margin: const EdgeInsets.symmetric(vertical: 2),
                                        child: Padding(
                                          padding: const EdgeInsets.all(8),
                                          child: Column(
                                            crossAxisAlignment: CrossAxisAlignment.start,
                                            children: [
                                              Text('P${e['period']}: ${e['subject']}', style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 12)),
                                              Text('${e['start']}-${e['end']}', style: const TextStyle(fontSize: 10, color: Colors.grey)),
                                              Text(e['faculty'] ?? '', style: const TextStyle(fontSize: 10)),
                                              if (e['classroom'] != null) Text('Room ${e['classroom']}', style: const TextStyle(fontSize: 10, color: Colors.blue)),
                                            ],
                                          ),
                                        ),
                                      ).animate().fadeIn(delay: (50 * (entries.indexOf(e) + 1)).ms)),
                                ],
                              ),
                            ).animate().fadeIn(delay: (100 * dayIdx).ms).slideX(begin: 0.1);
                          }),
                        ),
                      ),
                    ),
                  ],
                ),
    );
  }
}