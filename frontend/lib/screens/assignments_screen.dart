import 'package:flutter/material.dart';
import 'package:flutter_animate/flutter_animate.dart';
import '../services/api_service.dart';

class AssignmentsScreen extends StatefulWidget {
  final ApiService api;
  final String role;
  const AssignmentsScreen({super.key, required this.api, required this.role});
  @override
  State<AssignmentsScreen> createState() => _AssignmentsScreenState();
}

class _AssignmentsScreenState extends State<AssignmentsScreen> {
  List<dynamic> assignments = [];
  List<dynamic> subjects = [];
  List<dynamic> classes = [];
  bool loading = true;
  String error = '';

  @override
  void initState() {
    super.initState();
    _load();
    if (widget.role != 'student') _loadOptions();
  }

  Future<void> _load() async {
    try {
      if (widget.role == 'student') {
        assignments = await widget.api.getStudentAssignments();
      } else {
        assignments = await widget.api.getAssignments();
      }
    } catch (e) { error = e.toString(); }
    setState(() => loading = false);
  }

  Future<void> _loadOptions() async {
    try {
      final opts = await widget.api.getAssignmentOptions();
      setState(() {
        subjects = opts['subjects'] ?? [];
        classes = opts['classes'] ?? [];
      });
    } catch (_) {}
  }

  Color _statusColor(String s) {
    switch (s) {
      case 'Submitted': return Colors.green;
      case 'Overdue': return Colors.red;
      case 'Completed': return Colors.blue;
      default: return Colors.orange;
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Assignments'), backgroundColor: const Color(0xFF1E3A5F), foregroundColor: Colors.white,
        actions: [IconButton(icon: const Icon(Icons.refresh), onPressed: _load)]),
      body: loading
          ? const Center(child: CircularProgressIndicator())
          : error.isNotEmpty
              ? Center(child: Text(error))
              : assignments.isEmpty
                  ? const Center(child: Text('No assignments'))
                  : ListView.builder(
                      itemCount: assignments.length,
                      itemBuilder: (ctx, i) {
                        final a = assignments[i];
                        final status = a['status'] ?? 'Pending';
                        return Card(
                          margin: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
                          child: ListTile(
                            leading: CircleAvatar(backgroundColor: _statusColor(status), child: Text(status[0], style: const TextStyle(color: Colors.white))),
                            title: Text(a['title'] ?? ''),
                            subtitle: Text('${a['subject'] ?? ''} | Due: ${a['deadline']?.toString().substring(0, 16) ?? ''}'),
                            trailing: widget.role == 'student'
                                ? (status == 'Pending' || status == 'Overdue'
                                    ? ElevatedButton(
                                        onPressed: () async {
                                          try {
                                            await widget.api.submitAssignment(a['id']);
                                            _load();
                                          } catch (e) { ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(e.toString()))); }
                                        },
                                        child: const Text('Submit'),
                                      )
                                    : Text(status, style: TextStyle(color: _statusColor(status), fontWeight: FontWeight.bold)))
                                : Text(status, style: TextStyle(color: _statusColor(status))),
                          ),
                        ).animate().fadeIn(delay: (100 * i).ms).slideX(begin: 0.1);
                      },
                    ),
      floatingActionButton: (widget.role == 'faculty' || widget.role == 'admin')
          ? FloatingActionButton(
              backgroundColor: const Color(0xFF1E3A5F),
              onPressed: () => _showCreateDialog(context),
              child: const Icon(Icons.add, color: Colors.white),
            )
          : null,
    );
  }

  void _showCreateDialog(BuildContext context) {
    final titleCtrl = TextEditingController();
    final descCtrl = TextEditingController();
    final deadlineCtrl = TextEditingController(
      text: DateTime.now().add(const Duration(days: 7)).toString().substring(0, 19),
    );
    String? subjectId;
    String? classId;

    showDialog(
      context: context,
      builder: (_) => StatefulBuilder(
        builder: (dialogContext, setDialogState) => AlertDialog(
          title: const Text('Create Assignment'),
          content: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                TextField(controller: titleCtrl, decoration: const InputDecoration(labelText: 'Title', border: OutlineInputBorder())),
                const SizedBox(height: 8),
                TextField(controller: descCtrl, decoration: const InputDecoration(labelText: 'Description', border: OutlineInputBorder()), maxLines: 3),
                const SizedBox(height: 8),
                TextField(controller: deadlineCtrl, decoration: const InputDecoration(labelText: 'Deadline (YYYY-MM-DD HH:MM:SS)', border: OutlineInputBorder())),
                const SizedBox(height: 8),
                if (subjects.isEmpty)
                  const Text('No subjects found for your timetable. Upload a timetable first.',
                      style: TextStyle(color: Colors.orange)),
                DropdownButtonFormField<String>(
                  value: subjectId,
                  isExpanded: true,
                  decoration: const InputDecoration(labelText: 'Subject', border: OutlineInputBorder()),
                  items: [for (final s in subjects)
                    DropdownMenuItem<String>(value: s['id'].toString(), child: Text('${s['code']} - ${s['name']}'))],
                  onChanged: (v) => setDialogState(() => subjectId = v),
                ),
                const SizedBox(height: 8),
                DropdownButtonFormField<String>(
                  value: classId,
                  isExpanded: true,
                  decoration: const InputDecoration(labelText: 'Class', border: OutlineInputBorder()),
                  items: [for (final c in classes)
                    DropdownMenuItem<String>(value: c['id'].toString(), child: Text(c['name'].toString()))],
                  onChanged: (v) => setDialogState(() => classId = v),
                ),
              ],
            ),
          ),
          actions: [
            TextButton(onPressed: () => Navigator.pop(context), child: const Text('Cancel')),
            ElevatedButton(
              onPressed: () async {
                if (titleCtrl.text.trim().isEmpty) {
                  ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Enter a title.')));
                  return;
                }
                if (subjectId == null || classId == null) {
                  ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Select a subject and class.')));
                  return;
                }
                if (DateTime.tryParse(deadlineCtrl.text.replaceFirst(' ', 'T')) == null) {
                  ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Use YYYY-MM-DD HH:MM:SS for the deadline.')));
                  return;
                }
                try {
                  await widget.api.createAssignment({
                    'title': titleCtrl.text.trim(),
                    'description': descCtrl.text.trim(),
                    'subject_id': subjectId,
                    'class_id': classId,
                    'deadline': deadlineCtrl.text.trim(),
                  });
                  if (context.mounted) Navigator.pop(context);
                  _load();
                } catch (e) {
                  if (context.mounted) ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(e.toString())));
                }
              },
              child: const Text('Create'),
            ),
          ],
        ),
      ),
    );
  }
}

