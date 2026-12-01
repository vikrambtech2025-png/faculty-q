use serde::{Deserialize, Serialize};
// sqlx::FromRow removed: Any driver maps SQLite/Postgres types through dynamic rows.

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct User {
    pub id: String,
    pub email: String,
    pub password_hash: String,
    pub first_name: String,
    pub last_name: String,
    pub phone: Option<String>,
    pub is_active: i64,
    pub is_verified: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl<'r> sqlx::FromRow<'r, sqlx::any::AnyRow> for User {
    fn from_row(row: &'r sqlx::any::AnyRow) -> Result<Self, sqlx::Error> {
        use sqlx::Row;
        Ok(Self {
            id: row.try_get("id")?,
            email: row.try_get("email")?,
            password_hash: row.try_get("password_hash")?,
            first_name: row.try_get("first_name")?,
            last_name: row.try_get("last_name")?,
            phone: row.try_get("phone")?,
            is_active: row.try_get::<i64, _>("is_active").unwrap_or(1),
            is_verified: row.try_get::<i64, _>("is_verified").unwrap_or(0),
            created_at: row.try_get::<String, _>("created_at").unwrap_or_default(),
            updated_at: row.try_get::<String, _>("updated_at").unwrap_or_default(),
        })
    }
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct Role {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct Department {
    pub id: String,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct AcademicYear {
    pub id: String,
    pub name: String,
    pub start_date: String,
    pub end_date: String,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct Semester {
    pub id: String,
    pub academic_year_id: String,
    pub name: String,
    pub start_date: String,
    pub end_date: String,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct Subject {
    pub id: String,
    pub name: String,
    pub code: String,
    pub department_id: String,
    pub credits: i32,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct Class {
    pub id: String,
    pub name: String,
    pub department_id: String,
    pub academic_year_id: String,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct Section {
    pub id: String,
    pub class_id: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct Classroom {
    pub id: String,
    pub room_number: String,
    pub floor: i32,
    pub building: Option<String>,
    pub capacity: i32,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct FacultyProfile {
    pub id: String,
    pub user_id: String,
    pub employee_id: String,
    pub department_id: String,
    pub designation: String,
    pub qualification: Option<String>,
    pub specialization: Option<String>,
    pub is_available: bool,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct StudentProfile {
    pub id: String,
    pub user_id: String,
    pub roll_number: String,
    pub class_id: String,
    pub section_id: String,
    pub semester_id: String,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct Timetable {
    pub id: String,
    pub faculty_id: String,
    pub class_id: String,
    pub section_id: String,
    pub subject_id: String,
    pub semester_id: String,
    pub version_id: Option<String>,
    pub start_date: String,
    pub end_date: String,
    pub is_active: bool,
    pub is_approved: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct TimetableEntry {
    pub id: String,
    pub timetable_id: String,
    pub day_of_week: i32,
    pub period_number: i32,
    pub start_time: String,
    pub end_time: String,
    pub classroom_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct TimetableVersion {
    pub id: String,
    pub version_number: i32,
    pub description: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct Substitution {
    pub id: String,
    pub timetable_entry_id: String,
    pub original_faculty_id: String,
    pub substitute_faculty_id: String,
    pub substitution_date: String,
    pub status: String,
    pub reason: Option<String>,
    pub notes: Option<String>,
    pub requested_by: Option<String>,
    pub approved_by: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct Assignment {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub subject_id: String,
    pub class_id: String,
    pub section_id: Option<String>,
    pub faculty_id: String,
    pub deadline: String,
    pub attachments: Option<String>,
    pub is_cancelled: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct Project {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub subject_id: String,
    pub class_id: String,
    pub faculty_id: String,
    pub deadline: String,
    pub attachments: Option<String>,
    pub is_cancelled: bool,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct AssignmentSubmission {
    pub id: String,
    pub assignment_id: String,
    pub student_id: String,
    pub submitted_at: Option<String>,
    pub file_path: Option<String>,
    pub status: String,
    pub grade: Option<String>,
    pub feedback: Option<String>,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct Notification {
    pub id: String,
    pub user_id: String,
    pub title: String,
    pub message: String,
    pub notification_type: String,
    pub reference_id: Option<String>,
    pub is_read: bool,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct NotificationPreference {
    pub id: String,
    pub user_id: String,
    pub email_enabled: bool,
    pub in_app_enabled: bool,
    pub class_reminder_minutes: i32,
    pub deadline_reminder_hours: String,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct NotificationLog {
    pub id: String,
    pub notification_id: String,
    pub channel: String,
    pub status: String,
    pub error_message: Option<String>,
    pub sent_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize , Clone)]
pub struct EmailDeliveryLog {
    pub id: String,
    pub recipient_email: String,
    pub subject: String,
    pub status: String,
    pub error_message: Option<String>,
    pub sent_at: Option<String>,
    pub idempotency_key: Option<String>,
    pub created_at: String,
}

// DTOs
#[derive(Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub user: UserResponse,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserResponse {
    pub id: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub roles: Vec<String>,
    pub is_active: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateFacultyRequest {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
    pub employee_id: String,
    pub department_id: String,
    pub designation: Option<String>,
    pub qualification: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateStudentRequest {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
    pub roll_number: String,
    pub class_id: String,
    pub section_id: String,
    pub semester_id: String,
}