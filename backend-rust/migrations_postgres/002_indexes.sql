-- Add integrity and query indexes for existing databases
CREATE UNIQUE INDEX IF NOT EXISTS uq_timetable_slot ON timetable_entries(timetable_id, day_of_week, period_number);
CREATE INDEX IF NOT EXISTS ix_timetable_entries_timetable_id ON timetable_entries(timetable_id);
CREATE INDEX IF NOT EXISTS ix_timetable_entries_classroom_slot ON timetable_entries(classroom_id, day_of_week, period_number);

CREATE UNIQUE INDEX IF NOT EXISTS uq_assignment_submission ON assignment_submissions(assignment_id, student_id);
CREATE INDEX IF NOT EXISTS ix_assignment_submissions_assignment_id ON assignment_submissions(assignment_id);
CREATE INDEX IF NOT EXISTS ix_assignment_submissions_student_id ON assignment_submissions(student_id);

CREATE UNIQUE INDEX IF NOT EXISTS uq_faculty_availability_slot ON faculty_availability(faculty_id, day_of_week, period_number);
CREATE INDEX IF NOT EXISTS ix_faculty_availability_faculty_id ON faculty_availability(faculty_id);

CREATE INDEX IF NOT EXISTS ix_assignments_faculty_id ON assignments(faculty_id);
CREATE INDEX IF NOT EXISTS ix_assignments_class_id ON assignments(class_id);
CREATE INDEX IF NOT EXISTS ix_assignments_deadline ON assignments(deadline);
CREATE INDEX IF NOT EXISTS ix_assignments_faculty_cancelled ON assignments(faculty_id, is_cancelled);

CREATE INDEX IF NOT EXISTS ix_substitutions_timetable_entry_id ON substitutions(timetable_entry_id);
CREATE INDEX IF NOT EXISTS ix_substitutions_original_faculty_id ON substitutions(original_faculty_id);
CREATE INDEX IF NOT EXISTS ix_substitutions_substitute_faculty_id ON substitutions(substitute_faculty_id);
CREATE INDEX IF NOT EXISTS ix_substitutions_date_status ON substitutions(substitution_date, status);

CREATE INDEX IF NOT EXISTS ix_notifications_user_id ON notifications(user_id);
CREATE INDEX IF NOT EXISTS ix_notifications_user_read_created ON notifications(user_id, is_read, created_at);
CREATE INDEX IF NOT EXISTS ix_notifications_type_reference ON notifications(notification_type, reference_id);
