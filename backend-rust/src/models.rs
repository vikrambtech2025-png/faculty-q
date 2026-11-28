use serde::{Deserialize, Serialize};
use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct User {
    pub id: String,
    pub email: String,
    pub password_hash: String,
    pub first_name: String,
    pub last_name: String,
    pub phone: Option<String>,
    pub is_active: bool,
    pub is_verified: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Role {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Department {
    pub id: String,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct AcademicYear {
    pub id: String,
    pub name: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Semester {
    pub id: String,
    pub academic_year_id: String,
    pub name: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Subject {
    pub id: String,
    pub name: String,
    pub code: String,
    pub department_id: String,
    pub credits: i32,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Class {
    pub id: String,
    pub name: String,
    pub department_id: String,
    pub academic_year_id: String,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Section {
    pub id: String,
    pub class_id: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Classroom {
    pub id: String,
    pub room_number: String,
    pub floor: i32,
    pub building: Option<String>,
    pub capacity: i32,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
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

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct StudentProfile {
    pub id: String,
    pub user_id: String,
    pub roll_number: String,
    pub class_id: String,
    pub section_id: String,
    pub semester_id: String,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Timetable {
    pub id: String,
    pub faculty_id: String,
    pub class_id: String,
    pub section_id: String,
    pub subject_id: String,
    pub semester_id: String,
    pub version_id: Option<String>,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub is_active: bool,
    pub is_approved: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct TimetableEntry {
    pub id: String,
    pub timetable_id: String,
    pub day_of_week: i32,
    pub period_number: i32,
    pub start_time: String,
    pub end_time: String,
    pub classroom_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct TimetableVersion {
    pub id: String,
    pub version_number: i32,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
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
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Assignment {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub subject_id: String,
    pub class_id: String,
    pub section_id: Option<String>,
    pub faculty_id: String,
    pub deadline: DateTime<Utc>,
    pub attachments: Option<String>,
    pub is_cancelled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Project {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub subject_id: String,
    pub class_id: String,
    pub faculty_id: String,
    pub deadline: DateTime<Utc>,
    pub attachments: Option<String>,
    pub is_cancelled: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct AssignmentSubmission {
    pub id: String,
    pub assignment_id: String,
    pub student_id: String,
    pub submitted_at: Option<DateTime<Utc>>,
    pub file_path: Option<String>,
    pub status: String,
    pub grade: Option<String>,
    pub feedback: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Notification {
    pub id: String,
    pub user_id: String,
    pub title: String,
    pub message: String,
    pub notification_type: String,
    pub reference_id: Option<String>,
    pub is_read: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct NotificationPreference {
    pub id: String,
    pub user_id: String,
    pub email_enabled: bool,
    pub in_app_enabled: bool,
    pub class_reminder_minutes: i32,
    pub deadline_reminder_hours: String,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct NotificationLog {
    pub id: String,
    pub notification_id: String,
    pub channel: String,
    pub status: String,
    pub error_message: Option<String>,
    pub sent_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct EmailDeliveryLog {
    pub id: String,
    pub recipient_email: String,
    pub subject: String,
    pub status: String,
    pub error_message: Option<String>,
    pub sent_at: Option<DateTime<Utc>>,
    pub idempotency_key: Option<String>,
    pub created_at: DateTime<Utc>,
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