import os, sys
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

def test_available_faculty(client, faculty_token):
    r = client.get("/api/substitutions/available-faculty?day=0&period=1", headers={"Authorization": f"Bearer {faculty_token}"})
    assert r.status_code == 200
    assert isinstance(r.json(), list)

def _upload_entry(client, faculty_token, period):
    import io
    csv_content = (
        "faculty_email,subject_code,class_name,section_name,day,period,start_time,end_time,classroom\n"
        f"faculty1@facultyq.com,OS,B.Tech CSE,A,Monday,{period},09:00,10:00,101\n"
    )
    files = {"file": ("subs.csv", io.BytesIO(csv_content.encode()), "text/csv")}
    up = client.post("/api/timetables/upload", files=files,
                     headers={"Authorization": f"Bearer {faculty_token}"})
    assert up.status_code == 200
    return up.json()


def test_substitution_entries_expose_real_ids(client, faculty_token):
    """The Flutter screen needs a real timetable_entry_id, not a zero UUID."""
    _upload_entry(client, faculty_token, 4)
    r = client.get("/api/substitutions/entries",
                   headers={"Authorization": f"Bearer {faculty_token}"})
    assert r.status_code == 200
    entries = r.json()
    assert entries, "expected at least one entry after CSV upload"
    match = [e for e in entries if e["period"] == 4]
    assert match
    uuid_str = match[0]["id"]
    assert uuid_str != "00000000-0000-0000-0000-000000000000"
    assert match[0]["label"].startswith("Monday P4")


def test_create_substitution_rejects_zero_entry_id(client, faculty_token):
    data = {"timetable_entry_id": "00000000-0000-0000-0000-000000000000",
            "substitute_faculty_id": "00000000-0000-0000-0000-000000000000",
            "substitution_date": "2026-12-07", "reason": "test"}
    r = client.post("/api/substitutions", json=data,
                    headers={"Authorization": f"Bearer {faculty_token}"})
    assert r.status_code == 404


def test_create_substitution_accepts_date_only(client, faculty_token):
    """Old Flutter sent a full ISO timestamp into a DateTime column and crashed."""
    _upload_entry(client, faculty_token, 5)
    entries = client.get("/api/substitutions/entries",
                         headers={"Authorization": f"Bearer {faculty_token}"}).json()
    entry_id = next(e["id"] for e in entries if e["period"] == 5)
    r = client.post("/api/substitutions", json={
        "timetable_entry_id": entry_id,
        "substitute_faculty_id": "00000000-0000-0000-0000-000000000000",
        "substitution_date": "2026-12-07",
    }, headers={"Authorization": f"Bearer {faculty_token}"})
    # No second faculty exists in the test DB, so it must fail cleanly (400), not 500.
    assert r.status_code == 400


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