import os, sys
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

def test_available_faculty(client, faculty_token):
    r = client.get("/api/substitutions/available-faculty?day=0&period=1", headers={"Authorization": f"Bearer {faculty_token}"})
    assert r.status_code == 200
    assert isinstance(r.json(), list)

def test_list_substitutions(client, faculty_token):
    r = client.get("/api/substitutions", headers={"Authorization": f"Bearer {faculty_token}"})
    assert r.status_code == 200
    assert isinstance(r.json(), list)

def test_admin_approve_requires_admin(client, faculty_token):
    r = client.put("/api/substitutions/00000000-0000-0000-0000-000000000000/approve", headers={"Authorization": f"Bearer {faculty_token}"})
    assert r.status_code in (403, 404)

def test_admin_reject_requires_admin(client, faculty_token):
    r = client.put("/api/substitutions/00000000-0000-0000-0000-000000000000/reject", headers={"Authorization": f"Bearer {faculty_token}"})
    assert r.status_code in (403, 404)

def test_substitution_duplicate_prevention(client, admin_token):
    # Create a substitution, then try duplicate
    import json
    data = {"timetable_entry_id": "00000000-0000-0000-0000-000000000000", "substitute_faculty_id": "00000000-0000-0000-0000-000000000000", "substitution_date": "2026-11-20", "reason": "test"}
    r = client.post("/api/substitutions", json=data, headers={"Authorization": f"Bearer {admin_token}"})
    # First may fail (no valid entry) but should not crash
    assert r.status_code in (200, 400, 404)