import 'package:flutter/material.dart';
import 'package:flutter_animate/flutter_animate.dart';
import '../services/api_service.dart';

class SubstitutionScreen extends StatefulWidget {
  final ApiService api;
  const SubstitutionScreen({super.key, required this.api});
  @override
  State<SubstitutionScreen> createState() => _SubstitutionScreenState();
}

class _SubstitutionScreenState extends State<SubstitutionScreen> {
  List<dynamic> substitutions = [];
  List<dynamic> availableFaculty = [];
  List<dynamic> entries = [];
  bool loading = true;
  String error = '';
  String? selectedEntryId;
  int selectedDay = 0;
  int selectedPeriod = 1;

  @override
  void initState() { super.initState(); _load(); }

  Future<void> _load() async {
    try {
      entries = await widget.api.getTimetableEntries();
      if (selectedEntryId == null && entries.isNotEmpty) {
        selectedEntryId = entries.first['id'].toString();
        selectedDay = entries.first['day'] ?? 0;
        selectedPeriod = entries.first['period'] ?? 1;
      }
      substitutions = await widget.api.getSubstitutions();
      availableFaculty = await widget.api.getAvailableFaculty(selectedDay, selectedPeriod);
    } catch (e) { error = e.toString(); }
    setState(() => loading = false);
  }

  void _onEntryChanged(String? id) {
    final chosen = entries.firstWhere((e) => e['id'].toString() == id, orElse: () => null);
    setState(() {
      selectedEntryId = id;
      selectedDay = chosen?['day'] ?? 0;
      selectedPeriod = chosen?['period'] ?? 1;
      loading = true;
      error = '';
    });
    _load();
  }

  Future<void> _assignSubstitute(String facultyId) async {
    if (selectedEntryId == null) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(content: Text('Select a class period first.')),
      );
      return;
    }
    // Next future date matching the selected weekday (Dart weekday: Mon=1).
    var daysUntil = (selectedDay - DateTime.now().weekday + 1) % 7;
    if (daysUntil == 0) daysUntil = 7;
    final date = DateTime.now().add(Duration(days: daysUntil)).toString().substring(0, 10);
    try {
      await widget.api.createSubstitution({
        'timetable_entry_id': selectedEntryId,
        'substitute_faculty_id': facultyId,
        'substitution_date': date,
        'reason': 'Faculty unavailable',
      });
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Substitution requested for admin approval.')),
        );
      }
      _load();
    } catch (e) {
      if (mounted) ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(e.toString())));
    }
  }

  Color _statusColor(String s) {
    switch (s) {
      case 'Approved': return Colors.green;
      case 'Rejected': return Colors.red;
      case 'Completed': return Colors.blue;
      default: return Colors.orange;
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Substitutions'), backgroundColor: const Color(0xFF1E3A5F), foregroundColor: Colors.white,
        actions: [IconButton(icon: const Icon(Icons.refresh), onPressed: _load)]),
      body: loading
          ? const Center(child: CircularProgressIndicator())
          : error.isNotEmpty
              ? Center(child: Text(error))
              : SingleChildScrollView(
                  padding: const EdgeInsets.all(16),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      const Text('Class Period to Cover', style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold)),
                      const SizedBox(height: 8),
                      DropdownButtonFormField<String>(
                        value: selectedEntryId,
                        isExpanded: true,
                        decoration: const InputDecoration(labelText: 'Your class', border: OutlineInputBorder()),
                        items: [for (final e in entries)
                          DropdownMenuItem<String>(value: e['id'].toString(), child: Text(e['label'] ?? ''))],
                        onChanged: _onEntryChanged,
                      ),
                      if (entries.isEmpty)
                        const Padding(
                          padding: EdgeInsets.only(top: 8),
                          child: Text('No timetable entries found. Upload a timetable first.',
                              style: TextStyle(color: Colors.orange)),
                        ),
                      const SizedBox(height: 16),
                      const Text('Available Faculty', style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold)),
                      const SizedBox(height: 8),
                      if (availableFaculty.isEmpty)
                        const Text('No available faculty', style: TextStyle(color: Colors.grey))
                      else
                        ...availableFaculty.asMap().entries.map((entry) {
                          final i = entry.key;
                          final f = entry.value;
                          return Card(
                            child: ListTile(
                              leading: const Icon(Icons.person, color: Color(0xFF1E3A5F)),
                              title: Text(f['name'] ?? ''),
                              subtitle: Text('${f['department'] ?? ''} | ${f['designation'] ?? ''}'),
                              trailing: ElevatedButton(
                                onPressed: () => _assignSubstitute(f['id']),
                                child: const Text('Assign'),
                              ),
                            ),
                          ).animate().fadeIn(delay: (80 * i).ms).slideX(begin: 0.08);
                        }),
                      const SizedBox(height: 16),
                      const Text('Substitution History', style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold)),
                      const SizedBox(height: 8),
                      if (substitutions.isEmpty)
                        const Text('No substitutions', style: TextStyle(color: Colors.grey))
                      else
                        ...substitutions.asMap().entries.map((entry) {
                          final i = entry.key;
                          final s = entry.value;
                          return Card(
                            child: ListTile(
                              leading: CircleAvatar(backgroundColor: _statusColor(s['status'] ?? ''), child: Text((s['status'] ?? 'P')[0], style: const TextStyle(color: Colors.white))),
                              title: Text('${s['original'] ?? ''} → ${s['substitute'] ?? ''}'),
                              subtitle: Text('Status: ${s['status']} | ${s['date'] ?? ''}'),
                            ),
                          ).animate().fadeIn(delay: (80 * i).ms).slideX(begin: 0.08);
                        }),
                    ],
                  ),
                ),
    );
  }
}

