use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::SqlitePool;

#[derive(Deserialize)]
pub struct AvailableQuery {
    pub day: i32,
    pub period: i32,
}

pub async fn available_faculty(
    State(pool): State<SqlitePool>,
    Query(q): Query<AvailableQuery>,
) -> Json<serde_json::Value> {
    let rows = sqlx::query_as::<_, (String, String, String, String)>(
        "SELECT fp.id, u.first_name || ' ' || u.last_name, d.name, fp.designation
         FROM faculty_profiles fp
         JOIN users u ON fp.user_id = u.id
         JOIN departments d ON fp.department_id = d.id
         WHERE fp.id NOT IN (
             SELECT t.faculty_id FROM timetables t
             JOIN timetable_entries te ON te.timetable_id = t.id
             WHERE t.is_active = 1 AND te.day_of_week = ? AND te.period_number = ?
         )"
    )
    .bind(q.day)
    .bind(q.period)
    .fetch_all(&pool)
    .await
    .unwrap_or_default();
    let result: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "id": r.0, "name": r.1, "department": r.2, "designation": r.3
    })).collect();
    Json(json!(result))
}

pub async fn list(State(pool): State<SqlitePool>) -> Json<serde_json::Value> {
    let rows = sqlx::query_as::<_, (String, String, String, String, String, String)>(
        "SELECT s.id, s.status, s.substitution_date, 
                u1.first_name || ' ' || u1.last_name, u2.first_name || ' ' || u2.last_name, s.timetable_entry_id
         FROM substitutions s
         JOIN faculty_profiles fp1 ON s.original_faculty_id = fp1.id
         JOIN users u1 ON fp1.user_id = u1.id
         JOIN faculty_profiles fp2 ON s.substitute_faculty_id = fp2.id
         JOIN users u2 ON fp2.user_id = u2.id"
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();
    let result: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "id": r.0, "status": r.1, "date": r.2,
        "original": r.3, "substitute": r.4, "entry_id": r.5
    })).collect();
    Json(json!(result))
}

#[derive(serde::Deserialize)]
pub struct CreateSub {
    pub timetable_entry_id: String,
    pub substitute_faculty_id: String,
    pub substitution_date: String,
    pub reason: Option<String>,
}

pub async fn create(
    State(pool): State<SqlitePool>,
    Json(body): Json<CreateSub>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // Check for duplicate
    let existing: Option<String> = sqlx::query_scalar(
        "SELECT id FROM substitutions WHERE timetable_entry_id = ? AND substitution_date = ?"
    )
    .bind(&body.timetable_entry_id)
    .bind(&body.substitution_date)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if existing.is_some() {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Get original faculty from timetable entry
    let original_faculty_id: String = sqlx::query_scalar(
        "SELECT t.faculty_id FROM timetable_entries te JOIN timetables t ON te.timetable_id = t.id WHERE te.id = ?"
    )
    .bind(&body.timetable_entry_id)
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;

    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query("INSERT INTO substitutions (id, timetable_entry_id, original_faculty_id, substitute_faculty_id, substitution_date, status, reason, created_at, updated_at) VALUES (?, ?, ?, ?, ?, 'Pending', ?, ?, ?)")
        .bind(&id).bind(&body.timetable_entry_id).bind(&original_faculty_id)
        .bind(&body.substitute_faculty_id).bind(&body.substitution_date)
        .bind(&body.reason).bind(&now).bind(&now)
        .execute(&pool).await.map_err(|_| StatusCode::BAD_REQUEST)?;

    Ok(Json(json!({"id": id, "status": "Pending"})))
}

pub async fn approve(State(pool): State<SqlitePool>, Path(id): Path<String>) -> Json<serde_json::Value> {
    sqlx::query("UPDATE substitutions SET status = 'Approved', updated_at = ? WHERE id = ?")
        .bind(chrono::Utc::now().to_rfc3339()).bind(&id).execute(&pool).await.ok();
    Json(json!({"id": id, "status": "Approved"}))
}

pub async fn reject(State(pool): State<SqlitePool>, Path(id): Path<String>) -> Json<serde_json::Value> {
    sqlx::query("UPDATE substitutions SET status = 'Rejected', updated_at = ? WHERE id = ?")
        .bind(chrono::Utc::now().to_rfc3339()).bind(&id).execute(&pool).await.ok();
    Json(json!({"id": id, "status": "Rejected"}))
}