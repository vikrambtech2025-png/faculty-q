-- Enforce enum/range/nullability rules on existing SQLite databases.
-- Fresh databases can use stricter table definitions; triggers close the gap
-- for installations created before these rules existed.

CREATE TRIGGER IF NOT EXISTS trg_timetable_entries_slot_insert
BEFORE INSERT ON timetable_entries
WHEN (NEW.day_of_week < 0 OR NEW.day_of_week > 5 OR NEW.period_number < 1)
BEGIN SELECT RAISE(ABORT, 'invalid timetable slot'); END;

CREATE TRIGGER IF NOT EXISTS trg_timetable_entries_slot_update
BEFORE UPDATE ON timetable_entries
WHEN (NEW.day_of_week < 0 OR NEW.day_of_week > 5 OR NEW.period_number < 1)
BEGIN SELECT RAISE(ABORT, 'invalid timetable slot'); END;

CREATE TRIGGER IF NOT EXISTS trg_faculty_availability_slot_insert
BEFORE INSERT ON faculty_availability
WHEN (NEW.day_of_week < 0 OR NEW.day_of_week > 6 OR NEW.period_number < 1)
BEGIN SELECT RAISE(ABORT, 'invalid faculty availability slot'); END;

CREATE TRIGGER IF NOT EXISTS trg_faculty_availability_slot_update
BEFORE UPDATE ON faculty_availability
WHEN (NEW.day_of_week < 0 OR NEW.day_of_week > 6 OR NEW.period_number < 1)
BEGIN SELECT RAISE(ABORT, 'invalid faculty availability slot'); END;

CREATE TRIGGER IF NOT EXISTS trg_assignment_submissions_status_insert
BEFORE INSERT ON assignment_submissions
WHEN (NEW.status NOT IN ('Pending', 'Submitted', 'Overdue', 'Completed'))
BEGIN SELECT RAISE(ABORT, 'invalid assignment submission status'); END;

CREATE TRIGGER IF NOT EXISTS trg_assignment_submissions_status_update
BEFORE UPDATE ON assignment_submissions
WHEN (NEW.status NOT IN ('Pending', 'Submitted', 'Overdue', 'Completed'))
BEGIN SELECT RAISE(ABORT, 'invalid assignment submission status'); END;

CREATE TRIGGER IF NOT EXISTS trg_substitutions_status_insert
BEFORE INSERT ON substitutions
WHEN (NEW.status NOT IN ('Pending', 'Approved', 'Rejected', 'Completed'))
BEGIN SELECT RAISE(ABORT, 'invalid substitution status'); END;

CREATE TRIGGER IF NOT EXISTS trg_substitutions_status_update
BEFORE UPDATE ON substitutions
WHEN (NEW.status NOT IN ('Pending', 'Approved', 'Rejected', 'Completed'))
BEGIN SELECT RAISE(ABORT, 'invalid substitution status'); END;

CREATE TRIGGER IF NOT EXISTS trg_notifications_type_insert
BEFORE INSERT ON notifications
WHEN (
    NEW.notification_type NOT IN ('class_reminder', 'assignment_deadline', 'substitution', 'system')
    AND NEW.notification_type NOT LIKE 'assignment_deadline_%h'
)
BEGIN SELECT RAISE(ABORT, 'invalid notification type'); END;

CREATE TRIGGER IF NOT EXISTS trg_notifications_type_update
BEFORE UPDATE ON notifications
WHEN (
    NEW.notification_type NOT IN ('class_reminder', 'assignment_deadline', 'substitution', 'system')
    AND NEW.notification_type NOT LIKE 'assignment_deadline_%h'
)
BEGIN SELECT RAISE(ABORT, 'invalid notification type'); END;

CREATE TRIGGER IF NOT EXISTS trg_notification_logs_channel_insert
BEFORE INSERT ON notification_logs
WHEN (NEW.channel NOT IN ('in_app', 'email'))
BEGIN SELECT RAISE(ABORT, 'invalid notification channel'); END;

CREATE TRIGGER IF NOT EXISTS trg_notification_logs_channel_update
BEFORE UPDATE ON notification_logs
WHEN (NEW.channel NOT IN ('in_app', 'email'))
BEGIN SELECT RAISE(ABORT, 'invalid notification channel'); END;

CREATE TRIGGER IF NOT EXISTS trg_notification_logs_status_insert
BEFORE INSERT ON notification_logs
WHEN (NEW.status NOT IN ('pending', 'sent', 'failed', 'retrying'))
BEGIN SELECT RAISE(ABORT, 'invalid notification log status'); END;

CREATE TRIGGER IF NOT EXISTS trg_notification_logs_status_update
BEFORE UPDATE ON notification_logs
WHEN (NEW.status NOT IN ('pending', 'sent', 'failed', 'retrying'))
BEGIN SELECT RAISE(ABORT, 'invalid notification log status'); END;

CREATE TRIGGER IF NOT EXISTS trg_email_delivery_logs_status_insert
BEFORE INSERT ON email_delivery_logs
WHEN (NEW.status NOT IN ('pending', 'sent', 'failed', 'retrying'))
BEGIN SELECT RAISE(ABORT, 'invalid email delivery status'); END;

CREATE TRIGGER IF NOT EXISTS trg_email_delivery_logs_status_update
BEFORE UPDATE ON email_delivery_logs
WHEN (NEW.status NOT IN ('pending', 'sent', 'failed', 'retrying'))
BEGIN SELECT RAISE(ABORT, 'invalid email delivery status'); END;

CREATE TRIGGER IF NOT EXISTS trg_student_profiles_enrollment_date_insert
BEFORE INSERT ON student_profiles
WHEN (NEW.enrollment_date IS NULL)
BEGIN SELECT RAISE(ABORT, 'enrollment_date cannot be null'); END;

CREATE TRIGGER IF NOT EXISTS trg_student_profiles_enrollment_date_update
BEFORE UPDATE ON student_profiles
WHEN (NEW.enrollment_date IS NULL)
BEGIN SELECT RAISE(ABORT, 'enrollment_date cannot be null'); END;
