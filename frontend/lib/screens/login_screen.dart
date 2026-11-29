import 'package:flutter/material.dart';
import 'package:flutter_animate/flutter_animate.dart';
import '../services/api_service.dart';
import 'dashboard_screen.dart';

class LoginScreen extends StatefulWidget {
  const LoginScreen({super.key});
  @override
  State<LoginScreen> createState() => _LoginScreenState();
}

class _LoginScreenState extends State<LoginScreen> {
  final _api = ApiService();
  final _emailCtrl = TextEditingController();
  final _passCtrl = TextEditingController();
  bool _loading = false;
  String _error = '';
  String _loginMode = 'select';

  Future<void> _login() async {
    setState(() { _loading = true; _error = ''; });
    try {
      final data = await _api.login(_emailCtrl.text.trim(), _passCtrl.text);
      final user = data['user'];
      final roles = List<String>.from(user['roles'] ?? []);
      if (!mounted) return;
      final role = roles.contains('admin') ? 'admin' : (roles.contains('faculty') ? 'faculty' : 'student');
      Navigator.pushReplacement(context, MaterialPageRoute(builder: (_) => DashboardScreen(api: _api, user: user, role: role)));
    } catch (e) {
      setState(() => _error = e.toString().replaceFirst('Exception: ', ''));
    } finally {
      setState(() => _loading = false);
    }
  }

  void _quickLogin(String email, String password) {
    _emailCtrl.text = email;
    _passCtrl.text = password;
    _login();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: Center(
        child: SingleChildScrollView(
          padding: const EdgeInsets.all(24),
          child: ConstrainedBox(
            constraints: const BoxConstraints(maxWidth: 400),
            child: Column(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                const Icon(Icons.school, size: 64, color: Color(0xFF1E3A5F)).animate().fadeIn(duration: 600.ms).scale(begin: const Offset(0.5, 0.5)),
                const SizedBox(height: 16),
                const Text('FACULTY Q', style: TextStyle(fontSize: 28, fontWeight: FontWeight.bold, color: Color(0xFF1E3A5F))).animate().fadeIn(delay: 200.ms).slideY(begin: -0.3),
                const Text('Smart Faculty Scheduling & Reminder System', style: TextStyle(color: Colors.grey, fontSize: 12)).animate().fadeIn(delay: 300.ms),
                const SizedBox(height: 32),
                if (_loginMode == 'select') ...[
                  SizedBox(
                    width: double.infinity,
                    child: ElevatedButton(
                      style: ElevatedButton.styleFrom(backgroundColor: Colors.green, foregroundColor: Colors.white, padding: const EdgeInsets.symmetric(vertical: 16)),
                      onPressed: () => setState(() { _loginMode = 'faculty'; _error = ''; _emailCtrl.clear(); _passCtrl.clear(); }),
                      child: const Text('Login as Faculty', style: TextStyle(fontSize: 16, fontWeight: FontWeight.bold)),
                    ),
                  ),
                  const SizedBox(height: 16),
                  SizedBox(
                    width: double.infinity,
                    child: ElevatedButton(
                      style: ElevatedButton.styleFrom(backgroundColor: Colors.orange, foregroundColor: Colors.white, padding: const EdgeInsets.symmetric(vertical: 16)),
                      onPressed: () => setState(() { _loginMode = 'student'; _error = ''; _emailCtrl.clear(); _passCtrl.clear(); }),
                      child: const Text('Login as Student', style: TextStyle(fontSize: 16, fontWeight: FontWeight.bold)),
                    ),
                  ),
                  const SizedBox(height: 24),
                  TextButton(
                    onPressed: () => setState(() { _loginMode = 'admin'; _error = ''; _emailCtrl.clear(); _passCtrl.clear(); }),
                    child: const Text('Admin Login', style: TextStyle(color: Colors.grey)),
                  ),
                ],
                if (_loginMode == 'faculty' || _loginMode == 'student' || _loginMode == 'admin') ...[
                  Text(
                    _loginMode == 'faculty' ? 'Faculty Login' : (_loginMode == 'student' ? 'Student Login' : 'Admin Login'),
                    style: const TextStyle(fontSize: 20, fontWeight: FontWeight.bold),
                  ),
                  const SizedBox(height: 16),
                  TextField(controller: _emailCtrl, decoration: const InputDecoration(labelText: 'Email', border: OutlineInputBorder()), keyboardType: TextInputType.emailAddress),
                  const SizedBox(height: 12),
                  TextField(controller: _passCtrl, decoration: const InputDecoration(labelText: 'Password', border: OutlineInputBorder()), obscureText: true),
                  const SizedBox(height: 8),
                  if (_error.isNotEmpty) Text(_error, style: const TextStyle(color: Colors.red)),
                  const SizedBox(height: 16),
                  SizedBox(
                    width: double.infinity,
                    child: ElevatedButton(
                      style: ElevatedButton.styleFrom(backgroundColor: const Color(0xFF1E3A5F), foregroundColor: Colors.white, padding: const EdgeInsets.symmetric(vertical: 14)),
                      onPressed: _loading ? null : _login,
                      child: Text(_loading ? 'Signing in...' : 'Login'),
                    ),
                  ),
                  const SizedBox(height: 12),
                  TextButton(
                    onPressed: () => setState(() { _loginMode = 'select'; _error = ''; _emailCtrl.clear(); _passCtrl.clear(); }),
                    child: const Text('Back'),
                  ),
                ],
              ],
            ),
          ),
        ),
      ),
    );
  }
}