import os, sys
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from datetime import datetime, timedelta
from app.core.database import SessionLocal
from app.models.timetable import Timetable, TimetableEntry
from app.models.academic import Subject, Class, Section, Semester, Classroom
from app.models.faculty import FacultyProfile
from app.models.student import StudentProfile
from app.models.user import User
from app.models.notification import Notification
from app.services.notification_service import create_notification, create_class_reminder
from uuid import uuid4

def test_create_notification_no_duplicate():
    db = SessionLocal()
    user = db.query(User).filter(User.email == "admin@facultyq.com").first()
    assert user is not None
    ref = uuid4()
    n1 = create_notification(db, user.id, "Test Title", "Test message", "system", reference_id=ref)
    assert n1 is not None
    n2 = create_notification(db, user.id, "Test Title 2", "Test message 2", "system", reference_id=ref)
    assert n2.id == n1.id
    db.close()

def test_notification_preferences():
    db = SessionLocal()
    from app.models.notification import NotificationPreference
    user = db.query(User).filter(User.email == "student1@facultyq.com").first()
    pref = db.query(NotificationPreference).filter(NotificationPreference.user_id == user.id).first()
    if not pref:
        pref = NotificationPreference(user_id=user.id)
        db.add(pref)
        db.commit()
    assert pref.email_enabled in (True, False)
    db.close()

def test_class_reminder_creates_notifications():
    db = SessionLocal()
    entry = db.query(TimetableEntry).first()
    if entry is None:
        faculty = db.query(FacultyProfile).first()
        subj = db.query(Subject).first()
        cls = db.query(Class).first()
        sec = db.query(Section).first()
        sem = db.query(Semester).first()
        room = db.query(Classroom).first()
        tt = Timetable(faculty_id=faculty.id, class_id=cls.id, section_id=sec.id,
                       subject_id=subj.id, semester_id=sem.id, start_date=datetime.utcnow().date(),
                       end_date=datetime.utcnow().date(), is_active=True, is_approved=True)
        db.add(tt)
        db.flush()
        entry = TimetableEntry(timetable_id=tt.id, day_of_week=0, period_number=1,
                               start_time="09:00", end_time="09:45", classroom_id=room.id)
        db.add(entry)
        db.commit()
    faculty_user = entry.timetable.faculty.user
    sps = db.query(StudentProfile).filter(StudentProfile.class_id == entry.timetable.class_id).all()
    student_users = [sp.user for sp in sps]
    before = db.query(Notification).count()
    create_class_reminder(db, entry, faculty_user, student_users)
    after = db.query(Notification).count()
    assert after >= before + 1
    db.close()

def test_duplicate_notification_prevention():
    db = SessionLocal()
    user = db.query(User).filter(User.email == "admin@facultyq.com").first()
    ref = uuid4()
    n1 = create_notification(db, user.id, "Dup Test", "msg", "system", reference_id=ref)
    n2 = create_notification(db, user.id, "Dup Test 2", "msg 2", "system", reference_id=ref)
    assert n1.id == n2.id
    db.close()