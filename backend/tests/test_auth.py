def test_login_admin(client):
    r = client.post("/api/auth/login", json={"email": "admin@facultyq.com", "password": "admin123"})
    assert r.status_code == 200
    assert "admin" in r.json()["user"]["roles"]

def test_login_invalid(client):
    r = client.post("/api/auth/login", json={"email": "admin@facultyq.com", "password": "wrong"})
    assert r.status_code == 401


def test_login_unknown_email(client):
    r = client.post("/api/auth/login", json={"email": "nobody@facultyq.com", "password": "anything"})
    assert r.status_code == 401


def test_login_faculty_and_student(client, faculty_token, student_token):
    for token, expected_role in [(faculty_token, "faculty"), (student_token, "student")]:
        r = client.get("/api/auth/me", headers={"Authorization": f"Bearer {token}"})
        assert r.status_code == 200
        assert expected_role in r.json()["roles"]

def test_me(client, admin_token):
    r = client.get("/api/auth/me", headers={"Authorization": f"Bearer {admin_token}"})
    assert r.status_code == 200
    assert r.json()["email"] == "admin@facultyq.com"

def test_setup_refuses_second_admin(client):
    """Setup must not allow creating another admin once one exists."""
    r = client.post("/api/auth/setup", json={
        "email": "another@facultyq.com", "password": "secret123",
        "first_name": "Another", "last_name": "Admin",
    })
    assert r.status_code == 403


def test_unauthorized_access(client):
    r = client.get("/api/admin/dashboard")
    assert r.status_code == 401

def test_role_boundary(client, student_token):
    r = client.get("/api/admin/dashboard", headers={"Authorization": f"Bearer {student_token}"})
    assert r.status_code == 403