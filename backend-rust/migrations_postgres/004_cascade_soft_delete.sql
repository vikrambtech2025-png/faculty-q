-- Data lifecycle policy triggers for PostgreSQL.

CREATE OR REPLACE FUNCTION trg_assignments_delete_cascade_fn() RETURNS trigger AS $$
BEGIN
  DELETE FROM assignment_submissions WHERE assignment_id = OLD.id;
  RETURN OLD;
END;
$$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_assignments_delete_cascade ON assignments;
CREATE TRIGGER trg_assignments_delete_cascade AFTER DELETE ON assignments
FOR EACH ROW EXECUTE FUNCTION trg_assignments_delete_cascade_fn();

CREATE OR REPLACE FUNCTION trg_timetable_entries_delete_cascade_fn() RETURNS trigger AS $$
BEGIN
  DELETE FROM substitutions WHERE timetable_entry_id = OLD.id;
  RETURN OLD;
END;
$$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_timetable_entries_delete_cascade ON timetable_entries;
CREATE TRIGGER trg_timetable_entries_delete_cascade AFTER DELETE ON timetable_entries
FOR EACH ROW EXECUTE FUNCTION trg_timetable_entries_delete_cascade_fn();

CREATE OR REPLACE FUNCTION trg_timetables_delete_cascade_fn() RETURNS trigger AS $$
BEGIN
  DELETE FROM substitutions WHERE timetable_entry_id IN (SELECT id FROM timetable_entries WHERE timetable_id = OLD.id);
  DELETE FROM timetable_entries WHERE timetable_id = OLD.id;
  RETURN OLD;
END;
$$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_timetables_delete_cascade ON timetables;
CREATE TRIGGER trg_timetables_delete_cascade AFTER DELETE ON timetables
FOR EACH ROW EXECUTE FUNCTION trg_timetables_delete_cascade_fn();

CREATE OR REPLACE FUNCTION trg_notifications_delete_cascade_fn() RETURNS trigger AS $$
BEGIN
  DELETE FROM notification_logs WHERE notification_id = OLD.id;
  RETURN OLD;
END;
$$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_notifications_delete_cascade ON notifications;
CREATE TRIGGER trg_notifications_delete_cascade AFTER DELETE ON notifications
FOR EACH ROW EXECUTE FUNCTION trg_notifications_delete_cascade_fn();
