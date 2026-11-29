use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::SqlitePool;

#[derive(Deserialize)]
pub struct CreateAssignmentBody {
    pub title: String,
    pub description: Option<String>,
    pub subject_id: String,
    pub class_id: String,
    pub section_id: Option<String>,
    pub deadline: String,
    pub attachments: Option<String>,
}

pub async fn list(State(pool): State<SqlitePool>) -> Json<serde_json::Value> {
    let rows = sqlx::query_as::<_, (String, String, String, String, String, String, String)>(
        "SELECT a.id, a.title, s.name, a.deadline, u.first_name || ' ' || u.last_name, c.name, a.faculty_id
         FROM assignments a
         JOIN subjects s ON a.subject_id = s.id
         JOIN classes c ON a.class_id = c.id
         JOIN faculty_profiles fp ON a.faculty_id = fp.id
         JOIN users u ON fp.user_id = u.id
         WHERE a.is_cancelled = 0"
    )
    .fetch_all(&pool).await.unwrap_or_default();
    let result: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "id": r.0, "title": r.1, "subject": r.2, "deadline": r.3,
        "faculty": r.4, "class": r.5
    })).collect();
    Json(json!(result))
}

pub async fn create(
    auth: crate::auth_middleware::AuthUser,
    State(pool): State<SqlitePool>,
    Json(body): Json<CreateAssignmentBody>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let faculty_id: String = sqlx::query_scalar("SELECT id FROM faculty_profiles WHERE user_id = ?")
        .bind(&auth.user.id).fetch_one(&pool).await.map_err(|_| StatusCode::BAD_REQUEST)?;
    let deadline = chrono::NaiveDateTime::parse_from_str(&body.deadline, "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| chrono::NaiveDateTime::parse_from_str(&body.deadline, "%Y-%m-%d %H:%M:%S"))
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    sqlx::query("INSERT INTO assignments (id, title, description, subject_id, class_id, section_id, faculty_id, deadline, attachments, is_cancelled, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 0, ?, ?)")
        .bind(&id).bind(&body.title).bind(&body.description).bind(&body.subject_id)
        .bind(&body.class_id).bind(&body.section_id).bind(&faculty_id)
        .bind(deadline.to_string()).bind(&body.attachments).bind(&now).bind(&now)
        .execute(&pool).await.map_err(|_| StatusCode::BAD_REQUEST)?;
    Ok(Json(json!({"id": id, "title": body.title})))
}

pub async fn student_list(State(pool): State<SqlitePool>) -> Json<serde_json::Value> {
    // Return all non-cancelled assignments (filtering by student class would need auth context)
    let rows = sqlx::query_as::<_, (String, String, String, String, String)>(
        "SELECT a.id, a.title, s.name, a.deadline, u.first_name || ' ' || u.last_name
         FROM assignments a
         JOIN subjects s ON a.subject_id = s.id
         JOIN faculty_profiles fp ON a.faculty_id = fp.id
         JOIN users u ON fp.user_id = u.id
         WHERE a.is_cancelled = 0"
    )
    .fetch_all(&pool).await.unwrap_or_default();
    let result: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "id": r.0, "title": r.1, "subject": r.2, "deadline": r.3,
        "faculty": r.4, "status": "Pending"
    })).collect();
    Json(json!(result))
}

pub async fn update(State(pool): State<SqlitePool>, Path(id): Path<String>, Json(body): Json<CreateAssignmentBody>) -> StatusCode {
    let result = sqlx::query("UPDATE assignments SET title = ?, description = ?, deadline = ?, updated_at = ? WHERE id = ?")
        .bind(&body.title).bind(&body.description).bind(&body.deadline)
        .bind(chrono::Utc::now().to_rfc3339()).bind(&id)
        .execute(&pool).await;
    match result { Ok(r) if r.rows_affected() > 0 => StatusCode::OK, _ => StatusCode::NOT_FOUND }
}

pub async fn delete(State(pool): State<SqlitePool>, Path(id): Path<String>) -> Json<serde_json::Value> {
    sqlx::query("UPDATE assignments SET is_cancelled = 1 WHERE id = ?").bind(&id).execute(&pool).await.ok();
    Json(json!({"message": "Assignment cancelled"}))
}

pub async fn submit(
    auth: crate::auth_middleware::AuthUser,
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let sid = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    // Get student_id from authenticated user
    let student_id: String = sqlx::query_scalar("SELECT id FROM student_profiles WHERE user_id = ?")
        .bind(&auth.user.id).fetch_one(&pool).await.unwrap_or_default();
    sqlx::query("INSERT INTO assignment_submissions (id, assignment_id, student_id, submitted_at, status) VALUES (?, ?, ?, ?, 'Submitted')")
        .bind(&sid).bind(&id).bind(&student_id).bind(&now).execute(&pool).await.ok();
    Json(json!({"id": sid, "status": "Submitted"}))
}

pub async fn list_submissions(State(pool): State<SqlitePool>, Path(id): Path<String>) -> Json<serde_json::Value> {
    let rows = sqlx::query_as::<_, (String, String, String, String, Option<String>)>(
        "SELECT s.id, u.first_name || ' ' || u.last_name, st.roll_number, s.status, s.grade
         FROM assignment_submissions s
         JOIN student_profiles st ON s.student_id = st.id
         JOIN users u ON st.user_id = u.id
         WHERE s.assignment_id = ?"
    )
    .bind(&id).fetch_all(&pool).await.unwrap_or_default();
    let result: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "id": r.0, "student": r.1, "roll": r.2, "status": r.3, "grade": r.4
    })).collect();
    Json(json!(result))
}

pub async fn grade(State(pool): State<SqlitePool>, Path(id): Path<String>, Json(body): Json<serde_json::Value>) -> Json<serde_json::Value> {
    let grade = body.get("grade").and_then(|v| v.as_str()).unwrap_or("A");
    let feedback = body.get("feedback").and_then(|v| v.as_str());
    sqlx::query("UPDATE assignment_submissions SET grade = ?, feedback = ?, status = 'Completed' WHERE id = ?")
        .bind(grade).bind(feedback).bind(&id).execute(&pool).await.ok();
    Json(json!({"id": id, "grade": grade, "status": "Completed"}))
}

pub async fn list_projects(State(pool): State<SqlitePool>) -> Json<serde_json::Value> {
    let rows = sqlx::query_as::<_, (String, String, String, String)>(
        "SELECT p.id, p.title, s.name, p.deadline FROM projects p JOIN subjects s ON p.subject_id = s.id WHERE p.is_cancelled = 0"
    )
    .fetch_all(&pool).await.unwrap_or_default();
    let result: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "id": r.0, "title": r.1, "subject": r.2, "deadline": r.3
    })).collect();
    Json(json!(result))
}

pub async fn create_project(
    auth: crate::auth_middleware::AuthUser,
    State(pool): State<SqlitePool>,
    Json(body): Json<CreateAssignmentBody>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let faculty_id: String = sqlx::query_scalar("SELECT id FROM faculty_profiles WHERE user_id = ?")
        .bind(&auth.user.id).fetch_one(&pool).await.map_err(|_| StatusCode::BAD_REQUEST)?;
    let deadline = chrono::NaiveDateTime::parse_from_str(&body.deadline, "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| chrono::NaiveDateTime::parse_from_str(&body.deadline, "%Y-%m-%d %H:%M:%S"))
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    sqlx::query("INSERT INTO projects (id, title, description, subject_id, class_id, faculty_id, deadline, attachments, is_cancelled, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, 0, ?)")
        .bind(&id).bind(&body.title).bind(&body.description).bind(&body.subject_id)
        .bind(&body.class_id).bind(&faculty_id).bind(deadline.to_string()).bind(&body.attachments).bind(&now)
        .execute(&pool).await.map_err(|_| StatusCode::BAD_REQUEST)?;
    Ok(Json(json!({"id": id, "title": body.title})))
}