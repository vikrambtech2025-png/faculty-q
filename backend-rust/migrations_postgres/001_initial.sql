-- Users and Roles
CREATE TABLE IF NOT EXISTS roles (
    id TEXT PRIMARY KEY,
    name TEXT UNIQUE NOT NULL
);

CREATE TABLE IF NOT EXISTS users (
    id TEXT PRIMARY KEY,
    email TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    first_name TEXT NOT NULL,
    last_name TEXT NOT NULL,
    phone TEXT,
    is_active BOOLEAN DEFAULT TRUE,
    is_verified BOOLEAN DEFAULT FALSE,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS user_roles (
    user_id TEXT NOT NULL REFERENCES users(id),
    role_id TEXT NOT NULL REFERENCES roles(id),
    PRIMARY KEY (user_id, role_id)
);

-- Academic structure
CREATE TABLE IF NOT EXISTS departments (
    id TEXT PRIMARY KEY,
    name TEXT UNIQUE NOT NULL,
    code TEXT UNIQUE NOT NULL,
    description TEXT
);

CREATE TABLE IF NOT EXISTS academic_years (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    start_date TEXT NOT NULL,
    end_date TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS semesters (
    id TEXT PRIMARY KEY,
    academic_year_id TEXT NOT NULL REFERENCES academic_years(id),
    name TEXT NOT NULL,
    start_date TEXT NOT NULL,
    end_date TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS subjects (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    code TEXT UNIQUE NOT NULL,
    department_id TEXT NOT NULL REFERENCES departments(id),
    credits INTEGER DEFAULT 3
);

CREATE TABLE IF NOT EXISTS classes (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    department_id TEXT NOT NULL REFERENCES departments(id),
    academic_year_id TEXT NOT NULL REFERENCES academic_years(id)
);

CREATE TABLE IF NOT EXISTS sections (
    id TEXT PRIMARY KEY,
    class_id TEXT NOT NULL REFERENCES classes(id),
    name TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS classrooms (
    id TEXT PRIMARY KEY,
    room_number TEXT UNIQUE NOT NULL,
    floor INTEGER NOT NULL,
    building TEXT,
    capacity INTEGER DEFAULT 60
);

-- Faculty and Student profiles
CREATE TABLE IF NOT EXISTS faculty_profiles (
    id TEXT PRIMARY KEY,
    user_id TEXT UNIQUE NOT NULL REFERENCES users(id),
    employee_id TEXT UNIQUE NOT NULL,
    department_id TEXT NOT NULL REFERENCES departments(id),
    designation TEXT DEFAULT 'Assistant Professor',
    qualification TEXT,
    specialization TEXT,
    is_available BOOLEAN DEFAULT TRUE
);

CREATE TABLE IF NOT EXISTS faculty_availability (
    id TEXT PRIMARY KEY,
    faculty_id TEXT NOT NULL REFERENCES faculty_profiles(id),
    day_of_week INTEGER NOT NULL,
    period_number INTEGER NOT NULL,
    is_available BOOLEAN DEFAULT TRUE
);

CREATE TABLE IF NOT EXISTS student_profiles (
    id TEXT PRIMARY KEY,
    user_id TEXT UNIQUE NOT NULL REFERENCES users(id),
    roll_number TEXT UNIQUE NOT NULL,
    class_id TEXT NOT NULL REFERENCES classes(id),
    section_id TEXT NOT NULL REFERENCES sections(id),
    semester_id TEXT NOT NULL REFERENCES semesters(id),
    enrollment_date TEXT NOT NULL
);

-- Timetable
CREATE TABLE IF NOT EXISTS timetable_versions (
    id TEXT PRIMARY KEY,
    version_number INTEGER NOT NULL,
    description TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS timetables (
    id TEXT PRIMARY KEY,
    faculty_id TEXT NOT NULL REFERENCES faculty_profiles(id),
    class_id TEXT NOT NULL REFERENCES classes(id),
    section_id TEXT NOT NULL REFERENCES sections(id),
    subject_id TEXT NOT NULL REFERENCES subjects(id),
    semester_id TEXT NOT NULL REFERENCES semesters(id),
    version_id TEXT REFERENCES timetable_versions(id),
    start_date TEXT NOT NULL,
    end_date TEXT NOT NULL,
    is_active BOOLEAN DEFAULT TRUE,
    is_approved BOOLEAN DEFAULT FALSE,
    approved_by TEXT REFERENCES users(id),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS timetable_entries (
    id TEXT PRIMARY KEY,
    timetable_id TEXT NOT NULL REFERENCES timetables(id),
    day_of_week INTEGER NOT NULL,
    period_number INTEGER NOT NULL,
    start_time TEXT NOT NULL,
    end_time TEXT NOT NULL,
    classroom_id TEXT REFERENCES classrooms(id)
);

-- Substitution
CREATE TABLE IF NOT EXISTS substitutions (
    id TEXT PRIMARY KEY,
    timetable_entry_id TEXT NOT NULL REFERENCES timetable_entries(id),
    original_faculty_id TEXT NOT NULL REFERENCES faculty_profiles(id),
    substitute_faculty_id TEXT NOT NULL REFERENCES faculty_profiles(id),
    substitution_date TEXT NOT NULL,
    status TEXT DEFAULT 'Pending',
    reason TEXT,
    notes TEXT,
    requested_by TEXT REFERENCES users(id),
    approved_by TEXT REFERENCES users(id),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- Assignment
CREATE TABLE IF NOT EXISTS assignments (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    subject_id TEXT NOT NULL REFERENCES subjects(id),
    class_id TEXT NOT NULL REFERENCES classes(id),
    section_id TEXT,
    faculty_id TEXT NOT NULL REFERENCES faculty_profiles(id),
    deadline TEXT NOT NULL,
    attachments TEXT,
    is_cancelled BOOLEAN DEFAULT FALSE,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS projects (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    subject_id TEXT NOT NULL REFERENCES subjects(id),
    class_id TEXT NOT NULL REFERENCES classes(id),
    faculty_id TEXT NOT NULL REFERENCES faculty_profiles(id),
    deadline TEXT NOT NULL,
    attachments TEXT,
    is_cancelled BOOLEAN DEFAULT FALSE,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS assignment_submissions (
    id TEXT PRIMARY KEY,
    assignment_id TEXT NOT NULL REFERENCES assignments(id),
    student_id TEXT NOT NULL REFERENCES student_profiles(id),
    submitted_at TEXT,
    file_path TEXT,
    status TEXT DEFAULT 'Pending',
    grade TEXT,
    feedback TEXT
);

-- Notification
CREATE TABLE IF NOT EXISTS notifications (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users(id),
    title TEXT NOT NULL,
    message TEXT NOT NULL,
    notification_type TEXT NOT NULL,
    reference_id TEXT,
    is_read BOOLEAN DEFAULT FALSE,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS notification_preferences (
    id TEXT PRIMARY KEY,
    user_id TEXT UNIQUE NOT NULL REFERENCES users(id),
    email_enabled BOOLEAN DEFAULT TRUE,
    in_app_enabled BOOLEAN DEFAULT TRUE,
    class_reminder_minutes INTEGER DEFAULT 5,
    deadline_reminder_hours TEXT DEFAULT '24,12,1'
);

CREATE TABLE IF NOT EXISTS notification_logs (
    id TEXT PRIMARY KEY,
    notification_id TEXT NOT NULL REFERENCES notifications(id),
    channel TEXT NOT NULL,
    status TEXT DEFAULT 'pending',
    error_message TEXT,
    sent_at TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS email_delivery_logs (
    id TEXT PRIMARY KEY,
    recipient_email TEXT NOT NULL,
    subject TEXT NOT NULL,
    status TEXT DEFAULT 'pending',
    error_message TEXT,
    sent_at TEXT,
    idempotency_key TEXT UNIQUE,
    created_at TEXT NOT NULL
);

-- Seed roles
INSERT INTO roles (id, name) VALUES ('admin-role-id', 'admin') ON CONFLICT (id) DO NOTHING;
INSERT INTO roles (id, name) VALUES ('faculty-role-id', 'faculty') ON CONFLICT (id) DO NOTHING;
INSERT INTO roles (id, name) VALUES ('student-role-id', 'student') ON CONFLICT (id) DO NOTHING;