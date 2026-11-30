from sqlalchemy import create_engine, text
from sqlalchemy.orm import sessionmaker, declarative_base
from app.core.config import settings

engine = create_engine(settings.DATABASE_URL, pool_pre_ping=True)
SessionLocal = sessionmaker(autocommit=False, autoflush=False, bind=engine)
Base = declarative_base()


def ensure_indexes() -> None:
    """Create integrity/query indexes for existing SQLite/Postgres databases.

    create_all() does not add indexes or constraints to existing tables.
    These statements are idempotent so startup remains safe across upgrades.
    """
    statements = [
        "CREATE UNIQUE INDEX IF NOT EXISTS uq_timetable_slot ON timetable_entries(timetable_id, day_of_week, period_number)",
        "CREATE INDEX IF NOT EXISTS ix_timetable_entries_timetable_id ON timetable_entries(timetable_id)",
        "CREATE INDEX IF NOT EXISTS ix_timetable_entries_classroom_slot ON timetable_entries(classroom_id, day_of_week, period_number)",
        "CREATE UNIQUE INDEX IF NOT EXISTS uq_assignment_submission ON assignment_submissions(assignment_id, student_id)",
        "CREATE INDEX IF NOT EXISTS ix_assignment_submissions_assignment_id ON assignment_submissions(assignment_id)",
        "CREATE INDEX IF NOT EXISTS ix_assignment_submissions_student_id ON assignment_submissions(student_id)",
        "CREATE UNIQUE INDEX IF NOT EXISTS uq_faculty_availability_slot ON faculty_availability(faculty_id, day_of_week, period_number)",
        "CREATE INDEX IF NOT EXISTS ix_faculty_availability_faculty_id ON faculty_availability(faculty_id)",
        "CREATE INDEX IF NOT EXISTS ix_assignments_faculty_id ON assignments(faculty_id)",
        "CREATE INDEX IF NOT EXISTS ix_assignments_class_id ON assignments(class_id)",
        "CREATE INDEX IF NOT EXISTS ix_assignments_deadline ON assignments(deadline)",
        "CREATE INDEX IF NOT EXISTS ix_assignments_faculty_cancelled ON assignments(faculty_id, is_cancelled)",
        "CREATE INDEX IF NOT EXISTS ix_substitutions_timetable_entry_id ON substitutions(timetable_entry_id)",
        "CREATE INDEX IF NOT EXISTS ix_substitutions_original_faculty_id ON substitutions(original_faculty_id)",
        "CREATE INDEX IF NOT EXISTS ix_substitutions_substitute_faculty_id ON substitutions(substitute_faculty_id)",
        "CREATE INDEX IF NOT EXISTS ix_substitutions_date_status ON substitutions(substitution_date, status)",
        "CREATE INDEX IF NOT EXISTS ix_notifications_user_id ON notifications(user_id)",
        "CREATE INDEX IF NOT EXISTS ix_notifications_user_read_created ON notifications(user_id, is_read, created_at)",
        "CREATE INDEX IF NOT EXISTS ix_notifications_type_reference ON notifications(notification_type, reference_id)",
        "CREATE INDEX IF NOT EXISTS ix_timetables_faculty_active ON timetables(faculty_id, is_active)",
        "CREATE INDEX IF NOT EXISTS ix_timetables_class_active ON timetables(class_id, is_active)",
        "CREATE INDEX IF NOT EXISTS ix_notification_logs_notification_id ON notification_logs(notification_id)",
        "CREATE INDEX IF NOT EXISTS ix_email_delivery_logs_recipient ON email_delivery_logs(recipient_email)",
    ]
    with engine.begin() as conn:
        for stmt in statements:
            try:
                conn.execute(text(stmt))
            except Exception:
                # Keep startup resilient on databases that reject a specific index.
                pass

def ensure_constraints() -> None:
    """Enforce enum/range/nullability rules on existing SQLite databases.

    Fresh databases get CHECK constraints from the ORM models. SQLite cannot add
    CHECK/NOT NULL constraints to existing tables, so idempotent triggers close
    the gap for installations created before those constraints existed.
    """
    if engine.dialect.name != "sqlite":
        return

    checks = {
        "timetable_entries": {
            "slot": (
                "NEW.day_of_week < 0 OR NEW.day_of_week > 5 OR NEW.period_number < 1",
                "invalid timetable slot",
            ),
        },
        "faculty_availability": {
            "slot": (
                "NEW.day_of_week < 0 OR NEW.day_of_week > 6 OR NEW.period_number < 1",
                "invalid faculty availability slot",
            ),
        },
        "assignment_submissions": {
            "status": (
                "NEW.status NOT IN ('Pending', 'Submitted', 'Overdue', 'Completed')",
                "invalid assignment submission status",
            ),
        },
        "substitutions": {
            "status": (
                "NEW.status NOT IN ('Pending', 'Approved', 'Rejected', 'Completed')",
                "invalid substitution status",
            ),
        },
        "notifications": {
            "type": (
                "NEW.notification_type NOT IN "
                "('class_reminder', 'assignment_deadline', 'substitution', 'system') "
                "AND NEW.notification_type NOT LIKE 'assignment_deadline_%h'",
                "invalid notification type",
            ),
        },
        "notification_logs": {
            "channel": (
                "NEW.channel NOT IN ('in_app', 'email')",
                "invalid notification channel",
            ),
            "status": (
                "NEW.status NOT IN ('pending', 'sent', 'failed', 'retrying')",
                "invalid notification log status",
            ),
        },
        "email_delivery_logs": {
            "status": (
                "NEW.status NOT IN ('pending', 'sent', 'failed', 'retrying')",
                "invalid email delivery status",
            ),
        },
        "student_profiles": {
            "enrollment_date": (
                "NEW.enrollment_date IS NULL",
                "enrollment_date cannot be null",
            ),
        },
    }

    cascade_triggers = [
        (
            "trg_assignments_delete_cascade",
            "BEFORE DELETE ON assignments BEGIN "
            "DELETE FROM assignment_submissions WHERE assignment_id = OLD.id; END",
        ),
        (
            "trg_timetable_entries_delete_cascade",
            "BEFORE DELETE ON timetable_entries BEGIN "
            "DELETE FROM substitutions WHERE timetable_entry_id = OLD.id; END",
        ),
        (
            "trg_timetables_delete_cascade",
            "BEFORE DELETE ON timetables BEGIN "
            "DELETE FROM substitutions WHERE timetable_entry_id IN "
            "(SELECT id FROM timetable_entries WHERE timetable_id = OLD.id); "
            "DELETE FROM timetable_entries WHERE timetable_id = OLD.id; END",
        ),
        (
            "trg_notifications_delete_cascade",
            "BEFORE DELETE ON notifications BEGIN "
            "DELETE FROM notification_logs WHERE notification_id = OLD.id; END",
        ),
    ]

    with engine.begin() as conn:
        for table, rules in checks.items():
            for rule_name, (condition, message) in rules.items():
                for event in ("INSERT", "UPDATE"):
                    trigger_name = f"trg_{table}_{rule_name}_{event.lower()}"
                    conn.execute(text(
                        f"CREATE TRIGGER IF NOT EXISTS {trigger_name} "
                        f"BEFORE {event} ON {table} "
                        f"WHEN ({condition}) "
                        f"BEGIN SELECT RAISE(ABORT, '{message}'); END"
                    ))
        for trigger_name, body in cascade_triggers:
            conn.execute(text(f"CREATE TRIGGER IF NOT EXISTS {trigger_name} {body}"))


def get_db():
    db = SessionLocal()
    try:
        yield db
    finally:
        db.close()