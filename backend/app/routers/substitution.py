from fastapi import APIRouter, Depends, HTTPException
from sqlalchemy.orm import Session
from app.core.database import get_db
from app.core.deps import get_current_user, require_role
from app.models.substitution import Substitution
from app.models.timetable import Timetable, TimetableEntry
from app.models.faculty import FacultyProfile, FacultyAvailability
from pydantic import BaseModel
from typing import Optional
from uuid import UUID
from datetime import datetime

router = APIRouter(prefix="/api/substitutions", tags=["substitution"])

class CreateSubstitution(BaseModel):
    timetable_entry_id: str
    substitute_faculty_id: str
    substitution_date: str
    reason: Optional[str] = None

DAY_NAMES = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday']


@router.get("/entries")
def substitution_entries(user=Depends(get_current_user), db: Session = Depends(get_db)):
    """Timetable entries belonging to the current faculty, for choosing a period to cover."""
    from app.models.faculty import FacultyProfile
    fp = db.query(FacultyProfile).filter(FacultyProfile.user_id == user.id).first()
    if not fp:
        return []
    rows = db.query(TimetableEntry).join(Timetable).filter(
        Timetable.faculty_id == fp.id, Timetable.is_active == True  # noqa: E712
    ).order_by(TimetableEntry.day_of_week, TimetableEntry.period_number).all()
    return [{
        "id": str(e.id),
        "day": e.day_of_week,
        "period": e.period_number,
        "start": e.start_time,
        "end": e.end_time,
        "label": (f"{DAY_NAMES[e.day_of_week]} P{e.period_number} "
                  f"{e.start_time}-{e.end_time} | {e.timetable.subject.name} | "
                  f"{e.timetable.class_.name}-{e.timetable.section.name}"),
    } for e in rows]


@router.get("/available-faculty")
def available_faculty(day: int, period: int, user=Depends(get_current_user), db: Session = Depends(get_db)):
    # Faculty free during this day/period (Monday=0, matching DAY_MAP on upload)
    busy_ids = db.query(Timetable.faculty_id).join(
        TimetableEntry, TimetableEntry.timetable_id == Timetable.id
    ).filter(
        Timetable.is_active == True,  # noqa: E712
        TimetableEntry.day_of_week == day,
        TimetableEntry.period_number == period,
    ).all()
    busy_set = {b[0] for b in busy_ids}
    all_faculty = db.query(FacultyProfile).filter(FacultyProfile.is_available == True).all()  # noqa: E712
    available = [f for f in all_faculty if f.id not in busy_set]
    return [{"id": str(f.id), "name": f.user.first_name + " " + f.user.last_name,
             "department": f.department.name, "designation": f.designation} for f in available]

@router.post("")
def create_substitution(req: CreateSubstitution, user=Depends(require_role("faculty", "admin")),
                       db: Session = Depends(get_db)):
    from uuid import UUID as PyUUID
    from datetime import datetime as dt, timedelta
    try:
        entry_id = PyUUID(req.timetable_entry_id)
        substitute_id = PyUUID(req.substitute_faculty_id)
    except (ValueError, AttributeError):
        raise HTTPException(400, "Invalid entry or faculty id")
    try:
        sub_date = (dt.fromisoformat(req.substitution_date.replace('Z', '+00:00'))
                    .replace(tzinfo=None) if 'T' in req.substitution_date
                    else dt.strptime(req.substitution_date, '%Y-%m-%d'))
    except (ValueError, AttributeError, TypeError):
        raise HTTPException(400, "Invalid substitution_date")
    entry = db.query(TimetableEntry).filter(TimetableEntry.id == entry_id).first()
    if not entry:
        raise HTTPException(404, "Timetable entry not found")
    if not db.query(FacultyProfile).filter(FacultyProfile.id == substitute_id).first():
        raise HTTPException(400, "Substitute faculty not found")
    # Prevent duplicate substitution for the same entry on the same calendar day
    next_day = sub_date + timedelta(days=1)
    existing = db.query(Substitution).filter(
        Substitution.timetable_entry_id == entry_id,
        Substitution.substitution_date >= sub_date.replace(hour=0, minute=0, second=0, microsecond=0),
        Substitution.substitution_date < next_day.replace(hour=0, minute=0, second=0, microsecond=0),
    ).first()
    if existing:
        raise HTTPException(400, "Substitution already exists for this period")
    sub = Substitution(
        timetable_entry_id=entry_id,
        original_faculty_id=entry.timetable.faculty_id,
        substitute_faculty_id=substitute_id,
        substitution_date=sub_date,
        reason=req.reason,
        requested_by=user.id,
    )
    db.add(sub)
    db.commit()
    db.refresh(sub)
    return {"id": str(sub.id), "status": sub.status}

@router.get("")
def list_substitutions(user=Depends(get_current_user), db: Session = Depends(get_db)):
    subs = db.query(Substitution).all()
    return [{"id": str(s.id), "status": s.status, "date": str(s.substitution_date),
             "original": s.original_faculty.user.first_name + " " + s.original_faculty.user.last_name,
             "substitute": s.substitute_faculty.user.first_name + " " + s.substitute_faculty.user.last_name} for s in subs]

@router.put("/{sub_id}/approve")
def approve(sub_id: str, user=Depends(require_role("admin")), db: Session = Depends(get_db)):
    sub = db.query(Substitution).filter(Substitution.id == sub_id).first()
    if not sub:
        raise HTTPException(404, "Not found")
    sub.status = "Approved"
    sub.approved_by = user.id
    db.commit()
    # Notify substitute faculty
    from app.services.notification_service import create_notification
    notif_title = "Substitution Assigned"
    notif_msg = (
        f"You have been assigned as a substitute for {sub.original_faculty.user.first_name} {sub.original_faculty.user.last_name}'s class.\n"
        f"Date: {sub.substitution_date}\n"
        f"Subject: {sub.timetable_entry.timetable.subject.name}\n"
        f"Class: {sub.timetable_entry.timetable.class_.name} - Section {sub.timetable_entry.timetable.section.name}\n"
        f"Period: {sub.timetable_entry.period_number}"
    )
    create_notification(db, sub.substitute_faculty.user_id, notif_title, notif_msg, "substitution",
                        reference_id=sub.id)
    # Notify students in the class
    from app.models.student import StudentProfile
    students = db.query(StudentProfile).filter(
        StudentProfile.class_id == sub.timetable_entry.timetable.class_id,
        StudentProfile.section_id == sub.timetable_entry.timetable.section_id,
    ).all()
    for sp in students:
        smsg = (
            f"Your class has a substitute faculty.\n"
            f"Original: {sub.original_faculty.user.first_name} {sub.original_faculty.user.last_name}\n"
            f"Substitute: {sub.substitute_faculty.user.first_name} {sub.substitute_faculty.user.last_name}\n"
            f"Subject: {sub.timetable_entry.timetable.subject.name}\n"
            f"Date: {sub.substitution_date}\n"
            f"Period: {sub.timetable_entry.period_number}"
        )
        create_notification(db, sp.user_id, "Substitute Faculty Update", smsg, "substitution",
                            reference_id=sub.id)
    return {"id": str(sub.id), "status": sub.status}

@router.put("/{sub_id}/reject")
def reject(sub_id: str, user=Depends(require_role("admin")), db: Session = Depends(get_db)):
    sub = db.query(Substitution).filter(Substitution.id == sub_id).first()
    if not sub:
        raise HTTPException(404, "Not found")
    sub.status = "Rejected"
    db.commit()
    return {"id": str(sub.id), "status": sub.status}