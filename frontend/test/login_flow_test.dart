import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'package:frontend/screens/login_screen.dart';
import 'package:frontend/services/api_service.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('faculty email/password login opens the faculty dashboard',
      (tester) async {
    SharedPreferences.setMockInitialValues({});
    final api = FakeLoginApi();

    await tester.pumpWidget(MaterialApp(home: LoginScreen(api: api)));
    await tester.tap(find.text('Login as Faculty'));
    await tester.pumpAndSettle();

    await tester.enterText(
        find.byType(TextField).at(0), 'faculty@college.edu');
    await tester.enterText(find.byType(TextField).at(1), 'faculty123');
    await tester.tap(find.text('Login'));
    await tester.pumpAndSettle();

    expect(api.loginEmail, 'faculty@college.edu');
    expect(api.loginPassword, 'faculty123');
    expect(find.text('Faculty Dashboard'), findsOneWidget);

    final prefs = await SharedPreferences.getInstance();
    expect(prefs.getString('access_token'), 'test-access-token');
  });

  testWidgets('student email/password login opens the student dashboard',
      (tester) async {
    SharedPreferences.setMockInitialValues({});
    final api = FakeLoginApi();

    await tester.pumpWidget(MaterialApp(home: LoginScreen(api: api)));
    await tester.tap(find.text('Login as Student'));
    await tester.pumpAndSettle();

    await tester.enterText(
        find.byType(TextField).at(0), 'student@college.edu');
    await tester.enterText(find.byType(TextField).at(1), 'student123');
    await tester.tap(find.text('Login'));
    await tester.pumpAndSettle();

    expect(api.loginEmail, 'student@college.edu');
    expect(api.loginPassword, 'student123');
    expect(find.text('Student Dashboard'), findsOneWidget);
  });

  testWidgets('wrong password shows an error and stays on login',
      (tester) async {
    SharedPreferences.setMockInitialValues({});
    final api = FakeLoginApi(failLogin: true);

    await tester.pumpWidget(MaterialApp(home: LoginScreen(api: api)));
    await tester.tap(find.text('Login as Faculty'));
    await tester.pumpAndSettle();

    await tester.enterText(
        find.byType(TextField).at(0), 'faculty@college.edu');
    await tester.enterText(find.byType(TextField).at(1), 'wrong-password');
    await tester.tap(find.text('Login'));
    await tester.pumpAndSettle();

    expect(find.text('Invalid email or password'), findsOneWidget);
    expect(find.text('Faculty Dashboard'), findsNothing);
    expect(find.byType(LoginScreen), findsOneWidget);
  });
}

class FakeLoginApi extends ApiService {
  final bool failLogin;
  String? loginEmail;
  String? loginPassword;

  FakeLoginApi({this.failLogin = false});

  @override
  Future<Map<String, dynamic>> login(String email, String password) async {
    loginEmail = email;
    loginPassword = password;
    if (failLogin) throw Exception('Invalid email or password');
    await saveToken('test-access-token');
    final role = email.startsWith('student') ? 'student' : 'faculty';
    return {
      'access_token': 'test-access-token',
      'refresh_token': 'test-refresh-token',
      'user': {
        'id': '00000000-0000-0000-0000-000000000001',
        'email': email,
        'first_name': role == 'student' ? 'Student' : 'Faculty',
        'last_name': 'User',
        'roles': [role],
        'is_active': true,
      },
    };
  }

  @override
  Future<Map<String, dynamic>> getFacultyDashboard() async =>
      {'faculty_name': 'Faculty User'};

  @override
  Future<Map<String, dynamic>> getStudentDashboard() async =>
      {'student_name': 'Student User'};

  @override
  Future<Map<String, dynamic>> getUnreadCount() async => {'count': 0};
}
