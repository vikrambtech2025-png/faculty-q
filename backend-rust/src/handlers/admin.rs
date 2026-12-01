use axum::{
    extract::State,
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use serde_json::json;
use crate::db::{DbPool, rewrite_placeholders};
use crate::auth_middleware::AuthUser;

#[derive(Deserialize)]
pub struct CreateFacultyBody {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
    pub employee_id: String,
    pub department_id: String,
    pub designation: Option<String>,
    pub qualification: Option<String>,
}

#[derive(Deserialize)]
pub struct CreateStudentBody {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
    pub roll_number: String,
    pub class_id: String,
    pub section_id: String,
    pub semester_id: String,
}

pub async fn dashboard(
    auth: AuthUser,
    State(pool): State<DbPool>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    auth.require_role("admin")?;
    let total_faculty: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM faculty_profiles"))
        .fetch_one(&pool).await.unwrap_or(0);
    let total_students: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM student_profiles"))
        .fetch_one(&pool).await.unwrap_or(0);
    let total_users: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM users"))
        .fetch_one(&pool).await.unwrap_or(0);
    let active_timetables: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM timetables WHERE is_active = TRUE"))
        .fetch_one(&pool).await.unwrap_or(0);
    let total_assignments: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM assignments WHERE is_cancelled = FALSE"))
        .fetch_one(&pool).await.unwrap_or(0);
    let pending_subs: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM substitutions WHERE status = 'Pending'"))
        .fetch_one(&pool).await.unwrap_or(0);
    let recent_rows = sqlx::query_as::<_, (String, String, String, i64, String)>(
        "SELECT id, title, notification_type, is_read, created_at FROM notifications ORDER BY created_at DESC LIMIT 5"
    )
    .fetch_all(&pool).await.unwrap_or_default();
    let recent_notifications: Vec<serde_json::Value> = recent_rows.iter().map(|r| json!({
        "id": r.0, "title": r.1, "type": r.2, "is_read": r.3 != 0, "created_at": r.4
    })).collect();
    Ok(Json(json!({
        "total_faculty": total_faculty, "total_students": total_students, "total_users": total_users,
        "active_timetables": active_timetables, "total_assignments": total_assignments,
        "pending_substitutions": pending_subs, "recent_notifications": recent_notifications
    })))
}

pub async fn list_faculty(
    auth: AuthUser,
    State(pool): State<DbPool>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    auth.require_role("admin")?;
    let rows = sqlx::query_as::<_, (String, String, String, String, String, String)>(
        "SELECT fp.id, fp.employee_id, u.first_name || ' ' || u.last_name, u.email, d.name, fp.designation
         FROM faculty_profiles fp
         JOIN users u ON fp.user_id = u.id
         JOIN departments d ON fp.department_id = d.id"
    )
    .fetch_all(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let result: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "id": r.0, "employee_id": r.1, "name": r.2, "email": r.3,
        "department": r.4, "designation": r.5
    })).collect();
    Ok(Json(json!(result)))
}

pub async fn create_faculty(
    auth: AuthUser,
    State(pool): State<DbPool>,
    Json(body): Json<CreateFacultyBody>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    auth.require_role("admin")?;
    use crate::auth::hash_password;
    let user_id = uuid::Uuid::new_v4().to_string();
    let faculty_id = uuid::Uuid::new_v4().to_string();
    let password_hash = hash_password(&body.password).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let now = chrono::Utc::now().to_rfc3339();

    // Check duplicate email
    let exists: Option<String> = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM users WHERE email = ?"))
        .bind(&body.email).fetch_optional(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if exists.is_some() { return Err(StatusCode::BAD_REQUEST); }

    sqlx::query(&rewrite_placeholders("INSERT INTO users (id, email, password_hash, first_name, last_name, is_active, is_verified, created_at, updated_at) VALUES (?, ?, ?, ?, ?, TRUE, TRUE, ?, ?)"))
        .bind(&user_id).bind(&body.email).bind(&password_hash).bind(&body.first_name).bind(&body.last_name)
        .bind(&now).bind(&now)
        .execute(&pool).await.map_err(|_| StatusCode::BAD_REQUEST)?;

    let role_id: String = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM roles WHERE name = 'faculty'"))
        .fetch_one(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    sqlx::query(&rewrite_placeholders("INSERT INTO user_roles (user_id, role_id) VALUES (?, ?)"))
        .bind(&user_id).bind(&role_id).execute(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let designation = body.designation.unwrap_or_else(|| "Assistant Professor".to_string());
    let qualification = body.qualification.unwrap_or_default();
    sqlx::query(&rewrite_placeholders("INSERT INTO faculty_profiles (id, user_id, employee_id, department_id, designation, qualification) VALUES (?, ?, ?, ?, ?, ?)"))
        .bind(&faculty_id).bind(&user_id).bind(&body.employee_id).bind(&body.department_id)
        .bind(&designation).bind(&qualification)
        .execute(&pool).await.map_err(|_| StatusCode::BAD_REQUEST)?;

    Ok(Json(json!({"id": faculty_id, "email": body.email, "name": format!("{} {}", body.first_name, body.last_name)})))
}

pub async fn list_students(
    auth: AuthUser,
    State(pool): State<DbPool>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    auth.require_role("admin")?;
    let rows = sqlx::query_as::<_, (String, String, String, String)>(
        "SELECT sp.id, sp.roll_number, u.first_name || ' ' || u.last_name, u.email
         FROM student_profiles sp JOIN users u ON sp.user_id = u.id"
    )
    .fetch_all(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let result: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "id": r.0, "roll_number": r.1, "name": r.2, "email": r.3
    })).collect();
    Ok(Json(json!(result)))
}

pub async fn create_student(
    auth: AuthUser,
    State(pool): State<DbPool>,
    Json(body): Json<CreateStudentBody>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    auth.require_role("admin")?;
    use crate::auth::hash_password;
    let user_id = uuid::Uuid::new_v4().to_string();
    let student_id = uuid::Uuid::new_v4().to_string();
    let password_hash = hash_password(&body.password).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let now = chrono::Utc::now().to_rfc3339();

    let exists: Option<String> = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM users WHERE email = ?"))
        .bind(&body.email).fetch_optional(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if exists.is_some() { return Err(StatusCode::BAD_REQUEST); }

    sqlx::query(&rewrite_placeholders("INSERT INTO users (id, email, password_hash, first_name, last_name, is_active, is_verified, created_at, updated_at) VALUES (?, ?, ?, ?, ?, TRUE, TRUE, ?, ?)"))
        .bind(&user_id).bind(&body.email).bind(&password_hash).bind(&body.first_name).bind(&body.last_name)
        .bind(&now).bind(&now)
        .execute(&pool).await.map_err(|_| StatusCode::BAD_REQUEST)?;

    let role_id: String = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM roles WHERE name = 'student'"))
        .fetch_one(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    sqlx::query(&rewrite_placeholders("INSERT INTO user_roles (user_id, role_id) VALUES (?, ?)"))
        .bind(&user_id).bind(&role_id).execute(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    sqlx::query(&rewrite_placeholders("INSERT INTO student_profiles (id, user_id, roll_number, class_id, section_id, semester_id, enrollment_date) VALUES (?, ?, ?, ?, ?, ?, ?)"))
        .bind(&student_id).bind(&user_id).bind(&body.roll_number).bind(&body.class_id)
        .bind(&body.section_id).bind(&body.semester_id).bind(&now)
        .execute(&pool).await.map_err(|_| StatusCode::BAD_REQUEST)?;

    Ok(Json(json!({"id": student_id, "email": body.email, "name": format!("{} {}", body.first_name, body.last_name)})))
}