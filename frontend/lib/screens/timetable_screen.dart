import 'package:flutter/material.dart';
import '../services/api_service.dart';
import '../services/alarm_service.dart';
import '../widgets/time_picker.dart';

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
  bool _showEditor = false;
  int _editingDay = 0;
  List<dynamic> _editEntries = [];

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
    await _alarms.init();
    final count = await _alarms.scheduleFromWeekData(weekData);
    setState(() => scheduledCount = count);
    if (mounted) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Scheduled $count alarms')),
      );
    }
  }

  void _openEditor() {
    _editEntries = List.from(weekData['$_editingDay'] ?? []);
    setState(() => _showEditor = true);
  }

  void _closeEditor() => setState(() => _showEditor = false);

  void _saveEditor() {
    // Update weekData with edited entries
    weekData['$_editingDay'] = _editEntries;
    setState(() => _showEditor = false);
    ScaffoldMessenger.of(context).showSnackBar(
      const SnackBar(content: Text('Timetable updated. Tap "Schedule Alarms" to apply.')),
    );
  }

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
              : Stack(
                  children: [
                    Column(
                      children: [
                        Padding(
                          padding: const EdgeInsets.all(8),
                          child: Row(
                            children: [
                              ElevatedButton(
                                onPressed: _scheduleAlarms,
                                child: const Text('Schedule Alarms'),
                              ),
                              const SizedBox(width: 8),
                              ElevatedButton(
                                style: ElevatedButton.styleFrom(backgroundColor: Colors.green, foregroundColor: Colors.white),
                                onPressed: _openEditor,
                                child: const Text('Edit Periods'),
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
                                          )),
                                    ],
                                  ),
                                );
                              }),
                            ),
                          ),
                        ),
                      ],
                    ),
                    if (_showEditor) _editorModal(),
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
                    const Expanded(child: Text('Edit Periods', style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold))),
                    IconButton(onPressed: _closeEditor, icon: const Icon(Icons.close)),
                  ],
                ),
              ),
              SizedBox(
                height: 44,
                child: ListView(
                  scrollDirection: Axis.horizontal,
                  padding: const EdgeInsets.symmetric(horizontal: 12),
                  children: List.generate(6, (d) {
                    final active = _editingDay == d;
                    return Padding(
                      padding: const EdgeInsets.only(right: 6),
                      child: InkWell(
                        onTap: () {
                          _editEntries = List.from(weekData['$d'] ?? []);
                          setState(() => _editingDay = d);
                        },
                        child: Container(
                          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                          decoration: BoxDecoration(color: active ? Colors.blue : Colors.grey.shade200, borderRadius: BorderRadius.circular(16)),
                          child: Text(dayNames[d].substring(0, 3), style: TextStyle(color: active ? Colors.white : Colors.black87, fontWeight: FontWeight.w600, fontSize: 12)),
                        ),
                      ),
                    );
                  }),
                ),
              ),
              Expanded(
                child: ListView(
                  padding: const EdgeInsets.all(12),
                  children: [
                    ..._editEntries.asMap().entries.map((entry) {
                      final e = entry.value as Map<String, dynamic>;
                      return Card(
                        margin: const EdgeInsets.only(bottom: 12),
                        child: Padding(
                          padding: const EdgeInsets.all(12),
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Row(
                                children: [
                                  Container(padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4), decoration: BoxDecoration(color: Colors.blue, borderRadius: BorderRadius.circular(8)), child: Text('P${e['period']}', style: const TextStyle(color: Colors.white, fontWeight: FontWeight.bold))),
                                  const Spacer(),
                                ],
                              ),
                              const SizedBox(height: 8),
                              Text('Subject', style: const TextStyle(fontWeight: FontWeight.w600, fontSize: 13)),
                              const SizedBox(height: 4),
                              TextFormField(
                                initialValue: e['subject'] ?? '',
                                onChanged: (v) => e['subject'] = v,
                                decoration: const InputDecoration(border: OutlineInputBorder(), hintText: 'e.g., Mathematics'),
                              ),
                              const SizedBox(height: 8),
                              Text('Start Time', style: const TextStyle(fontWeight: FontWeight.w600, fontSize: 13)),
                              TimePicker(
                                time24: (e['start'] ?? '09:00').toString(),
                                onChange: (t) => e['start'] = t,
                              ),
                              const SizedBox(height: 8),
                              Text('End Time', style: const TextStyle(fontWeight: FontWeight.w600, fontSize: 13)),
                              TimePicker(
                                time24: (e['end'] ?? '09:45').toString(),
                                onChange: (t) => e['end'] = t,
                              ),
                              const SizedBox(height: 8),
                              Text('Faculty', style: const TextStyle(fontWeight: FontWeight.w600, fontSize: 13)),
                              const SizedBox(height: 4),
                              TextFormField(
                                initialValue: e['faculty'] ?? '',
                                onChanged: (v) => e['faculty'] = v,
                                decoration: const InputDecoration(border: OutlineInputBorder(), hintText: 'e.g., Dr. Smith'),
                              ),
                              const SizedBox(height: 8),
                              Text('Classroom', style: const TextStyle(fontWeight: FontWeight.w600, fontSize: 13)),
                              const SizedBox(height: 4),
                              TextFormField(
                                initialValue: e['classroom'] ?? '',
                                onChanged: (v) => e['classroom'] = v,
                                decoration: const InputDecoration(border: OutlineInputBorder(), hintText: 'e.g., 101'),
                              ),
                            ],
                          ),
                        ),
                      );
                    }),
                  ],
                ),
              ),
              Padding(
                padding: const EdgeInsets.all(12),
                child: Row(
                  children: [
                    Expanded(
                      child: ElevatedButton(
                        style: ElevatedButton.styleFrom(backgroundColor: Colors.green, foregroundColor: Colors.white, padding: const EdgeInsets.symmetric(vertical: 14)),
                        onPressed: _saveEditor,
                        child: const Text('Save & Schedule', style: TextStyle(fontWeight: FontWeight.bold)),
                      ),
                    ),
                    const SizedBox(width: 10),
                    Expanded(
                      child: ElevatedButton(
                        style: ElevatedButton.styleFrom(backgroundColor: Colors.grey, foregroundColor: Colors.white, padding: const EdgeInsets.symmetric(vertical: 14)),
                        onPressed: _closeEditor,
                        child: const Text('Cancel', style: TextStyle(fontWeight: FontWeight.bold)),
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
}