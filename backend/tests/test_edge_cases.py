import os, sys
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

def test_login_empty_credentials(client):
    r = client.post("/api/auth/login", json={"email": "", "password": ""})
    assert r.status_code in (401, 422)

def test_login_invalid_email(client):
    r = client.post("/api/auth/login", json={"email": "not-an-email", "password": "test123"})
    assert r.status_code in (401, 422)

def test_unauthorized_timetable_access(client):
    r = client.get("/api/timetables/today")
    assert r.status_code == 401

def test_unauthorized_assignment_create(client, student_token):
    r = client.post("/api/assignments", json={"title": "Hack", "subject_id": "x", "class_id": "x", "deadline": "2026-12-01"}, headers={"Authorization": f"Bearer {student_token}"})
    assert r.status_code == 403

def test_unauthorized_admin_access(client, faculty_token):
    r = client.get("/api/admin/dashboard", headers={"Authorization": f"Bearer {faculty_token}"})
    assert r.status_code == 403

def test_faculty_cannot_create_student(client, faculty_token):
    r = client.post("/api/admin/students", json={"email": "x@x.com", "password": "test1234", "first_name": "X", "last_name": "Y", "roll_number": "X1", "class_id": "x", "section_id": "x", "semester_id": "x"}, headers={"Authorization": f"Bearer {faculty_token}"})
    assert r.status_code == 403

def test_student_cannot_create_assignment(client, student_token):
    r = client.post("/api/assignments", json={"title": "Hack", "subject_id": "x", "class_id": "x", "deadline": "2026-12-01"}, headers={"Authorization": f"Bearer {student_token}"})
    assert r.status_code == 403

def test_health_check(client):
    r = client.get("/health")
    assert r.status_code == 200
    assert r.json()["status"] == "ok"

def test_refresh_token(client, admin_token):
    # Login to get refresh token
    r = client.post("/api/auth/login", json={"email": "admin@facultyq.com", "password": "admin123"})
    rt = r.json()["refresh_token"]
    r = client.post("/api/auth/refresh", json={"refresh_token": rt})
    assert r.status_code == 200
    assert "access_token" in r.json()

def test_invalid_refresh_token(client):
    r = client.post("/api/auth/refresh", json={"refresh_token": "invalid-token"})
    assert r.status_code == 401

def test_mark_all_read(client, admin_token):
    r = client.put("/api/notifications/read-all", headers={"Authorization": f"Bearer {admin_token}"})
    assert r.status_code == 200

def test_notification_preferences_update(client, admin_token):
    r = client.put("/api/notifications/preferences?email_enabled=false", headers={"Authorization": f"Bearer {admin_token}"})
    assert r.status_code == 200
    r = client.get("/api/notifications/preferences", headers={"Authorization": f"Bearer {admin_token}"})
    assert r.json()["email_enabled"] == False
    # Reset
    client.put("/api/notifications/preferences?email_enabled=true", headers={"Authorization": f"Bearer {admin_token}"})

def test_assignments_filter_by_class(client, faculty_token):
    r = client.get("/api/assignments", headers={"Authorization": f"Bearer {faculty_token}"})
    assert r.status_code == 200
    assert isinstance(r.json(), list)