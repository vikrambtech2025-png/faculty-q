-- Enforce enum/range/nullability rules for PostgreSQL.

CREATE OR REPLACE FUNCTION trg_timetable_entries_slot_fn() RETURNS trigger AS $$
BEGIN
  IF NEW.day_of_week < 0 OR NEW.day_of_week > 5 OR NEW.period_number < 1 THEN
    RAISE EXCEPTION 'invalid timetable slot';
  END IF;
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_timetable_entries_slot ON timetable_entries;
CREATE TRIGGER trg_timetable_entries_slot BEFORE INSERT OR UPDATE ON timetable_entries
FOR EACH ROW EXECUTE FUNCTION trg_timetable_entries_slot_fn();

CREATE OR REPLACE FUNCTION trg_faculty_availability_slot_fn() RETURNS trigger AS $$
BEGIN
  IF NEW.day_of_week < 0 OR NEW.day_of_week > 6 OR NEW.period_number < 1 THEN
    RAISE EXCEPTION 'invalid faculty availability slot';
  END IF;
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_faculty_availability_slot ON faculty_availability;
CREATE TRIGGER trg_faculty_availability_slot BEFORE INSERT OR UPDATE ON faculty_availability
FOR EACH ROW EXECUTE FUNCTION trg_faculty_availability_slot_fn();

CREATE OR REPLACE FUNCTION trg_assignment_submissions_status_fn() RETURNS trigger AS $$
BEGIN
  IF NEW.status NOT IN ('Pending','Submitted','Overdue','Completed') THEN
    RAISE EXCEPTION 'invalid assignment submission status';
  END IF;
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_assignment_submissions_status ON assignment_submissions;
CREATE TRIGGER trg_assignment_submissions_status BEFORE INSERT OR UPDATE ON assignment_submissions
FOR EACH ROW EXECUTE FUNCTION trg_assignment_submissions_status_fn();

CREATE OR REPLACE FUNCTION trg_substitutions_status_fn() RETURNS trigger AS $$
BEGIN
  IF NEW.status NOT IN ('Pending','Approved','Rejected','Completed') THEN
    RAISE EXCEPTION 'invalid substitution status';
  END IF;
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_substitutions_status ON substitutions;
CREATE TRIGGER trg_substitutions_status BEFORE INSERT OR UPDATE ON substitutions
FOR EACH ROW EXECUTE FUNCTION trg_substitutions_status_fn();

CREATE OR REPLACE FUNCTION trg_notifications_type_fn() RETURNS trigger AS $$
BEGIN
  IF NOT (NEW.notification_type IN ('class_reminder','assignment_deadline','substitution','system') OR NEW.notification_type LIKE 'assignment_deadline_%h') THEN
    RAISE EXCEPTION 'invalid notification type';
  END IF;
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_notifications_type ON notifications;
CREATE TRIGGER trg_notifications_type BEFORE INSERT OR UPDATE ON notifications
FOR EACH ROW EXECUTE FUNCTION trg_notifications_type_fn();

CREATE OR REPLACE FUNCTION trg_notification_logs_channel_fn() RETURNS trigger AS $$
BEGIN
  IF NEW.channel NOT IN ('in_app','email') THEN RAISE EXCEPTION 'invalid notification channel'; END IF;
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_notification_logs_channel ON notification_logs;
CREATE TRIGGER trg_notification_logs_channel BEFORE INSERT OR UPDATE ON notification_logs
FOR EACH ROW EXECUTE FUNCTION trg_notification_logs_channel_fn();

CREATE OR REPLACE FUNCTION trg_notification_logs_status_fn() RETURNS trigger AS $$
BEGIN
  IF NEW.status NOT IN ('pending','sent','failed','retrying') THEN RAISE EXCEPTION 'invalid notification log status'; END IF;
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_notification_logs_status ON notification_logs;
CREATE TRIGGER trg_notification_logs_status BEFORE INSERT OR UPDATE ON notification_logs
FOR EACH ROW EXECUTE FUNCTION trg_notification_logs_status_fn();

CREATE OR REPLACE FUNCTION trg_email_delivery_logs_status_fn() RETURNS trigger AS $$
BEGIN
  IF NEW.status NOT IN ('pending','sent','failed','retrying') THEN RAISE EXCEPTION 'invalid email delivery status'; END IF;
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_email_delivery_logs_status ON email_delivery_logs;
CREATE TRIGGER trg_email_delivery_logs_status BEFORE INSERT OR UPDATE ON email_delivery_logs
FOR EACH ROW EXECUTE FUNCTION trg_email_delivery_logs_status_fn();

CREATE OR REPLACE FUNCTION trg_student_profiles_enrollment_date_fn() RETURNS trigger AS $$
BEGIN
  IF NEW.enrollment_date IS NULL THEN RAISE EXCEPTION 'enrollment_date cannot be null'; END IF;
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;
DROP TRIGGER IF EXISTS trg_student_profiles_enrollment_date ON student_profiles;
CREATE TRIGGER trg_student_profiles_enrollment_date BEFORE INSERT OR UPDATE ON student_profiles
FOR EACH ROW EXECUTE FUNCTION trg_student_profiles_enrollment_date_fn();
