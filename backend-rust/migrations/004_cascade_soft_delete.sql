-- Data lifecycle policy:
--   Soft delete: users.is_active, assignments/projects.is_cancelled, timetables.is_active.
--   Hard delete: cascades only to dependent rows below; audit logs are preserved.
-- These triggers emulate ON DELETE CASCADE for databases created before explicit
-- cascading foreign keys existed.

CREATE TRIGGER IF NOT EXISTS trg_assignments_delete_cascade
BEFORE DELETE ON assignments
BEGIN
    DELETE FROM assignment_submissions WHERE assignment_id = OLD.id;
END;

CREATE TRIGGER IF NOT EXISTS trg_timetable_entries_delete_cascade
BEFORE DELETE ON timetable_entries
BEGIN
    DELETE FROM substitutions WHERE timetable_entry_id = OLD.id;
END;

CREATE TRIGGER IF NOT EXISTS trg_timetables_delete_cascade
BEFORE DELETE ON timetables
BEGIN
    DELETE FROM substitutions
    WHERE timetable_entry_id IN (SELECT id FROM timetable_entries WHERE timetable_id = OLD.id);
    DELETE FROM timetable_entries WHERE timetable_id = OLD.id;
END;

CREATE TRIGGER IF NOT EXISTS trg_notifications_delete_cascade
BEFORE DELETE ON notifications
BEGIN
    DELETE FROM notification_logs WHERE notification_id = OLD.id;
END;
