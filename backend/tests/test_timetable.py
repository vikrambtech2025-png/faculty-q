import io
from unittest.mock import patch
from datetime import datetime as real_datetime


class _FakeMondayDateTime:
    @staticmethod
    def utcnow():
        # 2026-12-07 is a Monday
        return real_datetime(2026, 12, 7, 9, 0, 0)


def test_today_timetable(client, faculty_token):
    r = client.get("/api/timetables/today", headers={"Authorization": f"Bearer {faculty_token}"})
    assert r.status_code == 200

def test_week_timetable(client, faculty_token):
    r = client.get("/api/timetables/week", headers={"Authorization": f"Bearer {faculty_token}"})
    assert r.status_code == 200

def test_list_timetables(client, faculty_token):
    r = client.get("/api/timetables", headers={"Authorization": f"Bearer {faculty_token}"})
    assert r.status_code == 200

def test_upload_csv(client, faculty_token):
    csv_content = "faculty_email,subject_code,class_name,section_name,day,period,start_time,end_time,classroom\nfaculty1@facultyq.com,DS,B.Tech CSE,A,Tuesday,2,09:45,10:35,102\n"
    files = {"file": ("test.csv", io.BytesIO(csv_content.encode()), "text/csv")}
    r = client.post("/api/timetables/upload", files=files, headers={"Authorization": f"Bearer {faculty_token}"})
    assert r.status_code == 200
    data = r.json()
    assert data["timetables_created"] >= 1

def test_conflict_detection(client, faculty_token):
    csv_content = "faculty_email,subject_code,class_name,section_name,day,period,start_time,end_time,classroom\nfaculty1@facultyq.com,DS,B.Tech CSE,A,Tuesday,2,10:00,10:45,102\n"
    files = {"file": ("conflict.csv", io.BytesIO(csv_content.encode()), "text/csv")}
    r = client.post("/api/timetables/upload", files=files, headers={"Authorization": f"Bearer {faculty_token}"})
    assert r.status_code == 200
    data = r.json()
    assert len(data["conflicts"]) > 0

def test_today_on_monday_includes_monday_classes(client, faculty_token):
    """Regression: /today used weekday()-1, which mapped Monday to -1 and hid Monday classes."""
    csv_content = (
        "faculty_email,subject_code,class_name,section_name,day,period,start_time,end_time,classroom\n"
        "faculty1@facultyq.com,DS,B.Tech CSE,A,Monday,3,09:00,10:00,101\n"
    )
    files = {"file": ("monday.csv", io.BytesIO(csv_content.encode()), "text/csv")}
    up = client.post("/api/timetables/upload", files=files,
                     headers={"Authorization": f"Bearer {faculty_token}"})
    assert up.status_code == 200
    assert up.json()["timetables_created"] >= 1

    with patch("app.routers.timetable.datetime", _FakeMondayDateTime):
        r = client.get("/api/timetables/today",
                       headers={"Authorization": f"Bearer {faculty_token}"})
    assert r.status_code == 200
    entries = r.json()
    assert any(e["period"] == 3 for e in entries), f"Monday classes missing: {entries}"