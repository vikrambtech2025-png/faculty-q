use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use serde_json::json;
use chrono::Datelike;
use sqlx::SqlitePool;
use std::collections::HashMap;

#[derive(Deserialize)]
pub struct TimetableFilter {
    pub faculty_id: Option<String>,
    pub class_id: Option<String>,
    pub section_id: Option<String>,
}

pub async fn list(
    State(pool): State<SqlitePool>,
    Query(f): Query<TimetableFilter>,
) -> Json<serde_json::Value> {
    let mut query = String::from(
        "SELECT t.id, u.first_name || ' ' || u.last_name, t.faculty_id, s.name, t.subject_id, c.name, t.class_id, sec.name, t.section_id, t.start_date, t.end_date, t.is_approved, t.version_id FROM timetables t JOIN faculty_profiles fp ON t.faculty_id = fp.id JOIN users u ON fp.user_id = u.id JOIN subjects s ON t.subject_id = s.id JOIN classes c ON t.class_id = c.id JOIN sections sec ON t.section_id = sec.id WHERE t.is_active = 1"
    );
    if f.faculty_id.is_some() { query.push_str(" AND t.faculty_id = ?"); }
    if f.class_id.is_some() { query.push_str(" AND t.class_id = ?"); }
    if f.section_id.is_some() { query.push_str(" AND t.section_id = ?"); }

    let mut q = sqlx::query_as::<_, (String, String, String, String, String, String, String, String, String, String, String, bool, Option<String>)>(&query);
    if let Some(fid) = &f.faculty_id { q = q.bind(fid); }
    if let Some(cid) = &f.class_id { q = q.bind(cid); }
    if let Some(sid) = &f.section_id { q = q.bind(sid); }

    let rows = q.fetch_all(&pool).await.unwrap_or_default();
    let result: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "id": r.0, "faculty": r.1, "faculty_id": r.2, "subject": r.3, "subject_id": r.4,
        "class": r.5, "class_id": r.6, "section": r.7, "section_id": r.8,
        "start_date": r.9, "end_date": r.10, "is_approved": r.11, "version": r.12
    })).collect();
    Json(json!(result))
}

pub async fn today(State(pool): State<SqlitePool>) -> Json<serde_json::Value> {
    // Monday=0 in our system (SQLite: strftime('%w') gives 0=Sunday)
    let day_of_week = chrono::Utc::now().weekday().num_days_from_monday() as i32;
    let rows = sqlx::query_as::<_, (i32, String, String, String, String, String, String, Option<String>, i32)>(
        "SELECT te.period_number, te.start_time, te.end_time, s.name, u.first_name || ' ' || u.last_name, c.name, sec.name, cr.room_number, cr.floor
         FROM timetable_entries te
         JOIN timetables t ON te.timetable_id = t.id
         JOIN subjects s ON t.subject_id = s.id
         JOIN faculty_profiles fp ON t.faculty_id = fp.id
         JOIN users u ON fp.user_id = u.id
         JOIN classes c ON t.class_id = c.id
         JOIN sections sec ON t.section_id = sec.id
         LEFT JOIN classrooms cr ON te.classroom_id = cr.id
         WHERE t.is_active = 1 AND te.day_of_week = ?"
    )
    .bind(day_of_week)
    .fetch_all(&pool)
    .await
    .unwrap_or_default();
    let result: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "period": r.0, "start": r.1, "end": r.2, "subject": r.3, "faculty": r.4,
        "class": r.5, "section": r.6, "classroom": r.7, "floor": r.8
    })).collect();
    Json(json!(result))
}

pub async fn week(State(pool): State<SqlitePool>) -> Json<serde_json::Value> {
    let rows = sqlx::query_as::<_, (i32, i32, String, String, String, String, String, String, Option<String>)>(
        "SELECT te.day_of_week, te.period_number, te.start_time, te.end_time, s.name, u.first_name || ' ' || u.last_name, c.name, sec.name, cr.room_number
         FROM timetable_entries te
         JOIN timetables t ON te.timetable_id = t.id
         JOIN subjects s ON t.subject_id = s.id
         JOIN faculty_profiles fp ON t.faculty_id = fp.id
         JOIN users u ON fp.user_id = u.id
         JOIN classes c ON t.class_id = c.id
         JOIN sections sec ON t.section_id = sec.id
         LEFT JOIN classrooms cr ON te.classroom_id = cr.id
         WHERE t.is_active = 1"
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();
    let mut result: HashMap<i32, Vec<serde_json::Value>> = HashMap::new();
    for r in &rows {
        result.entry(r.0).or_default().push(json!({
            "period": r.1, "start": r.2, "end": r.3, "subject": r.4, "faculty": r.5,
            "class": r.6, "section": r.7, "classroom": r.8
        }));
    }
    Json(json!(result))
}

pub async fn history(State(pool): State<SqlitePool>) -> Json<serde_json::Value> {
    let rows = sqlx::query_as::<_, (String, String, String, String, String, String, String, bool)>(
        "SELECT t.id, u.first_name || ' ' || u.last_name, s.name, c.name, sec.name, t.start_date, t.end_date, t.is_active
         FROM timetables t
         JOIN faculty_profiles fp ON t.faculty_id = fp.id
         JOIN users u ON fp.user_id = u.id
         JOIN subjects s ON t.subject_id = s.id
         JOIN classes c ON t.class_id = c.id
         JOIN sections sec ON t.section_id = sec.id
         ORDER BY t.created_at DESC"
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();
    let result: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "id": r.0, "faculty": r.1, "subject": r.2, "class": r.3, "section": r.4,
        "start_date": r.5, "end_date": r.6, "is_active": r.7
    })).collect();
    Json(json!(result))
}

pub async fn upload(State(pool): State<SqlitePool>, body: String) -> Json<serde_json::Value> {
    // Simple CSV parsing placeholder - full implementation would parse CSV
    Json(json!({"message": "Upload endpoint ready", "rows_received": body.lines().count()}))
}

pub async fn approve(State(pool): State<SqlitePool>, Path(id): Path<String>) -> StatusCode {
    let result = sqlx::query("UPDATE timetables SET is_approved = 1 WHERE id = ?")
        .bind(&id).execute(&pool).await;
    match result {
        Ok(r) if r.rows_affected() > 0 => StatusCode::OK,
        _ => StatusCode::NOT_FOUND,
    }
}

pub async fn deactivate(State(pool): State<SqlitePool>, Path(id): Path<String>) -> StatusCode {
    let result = sqlx::query("UPDATE timetables SET is_active = 0 WHERE id = ?")
        .bind(&id).execute(&pool).await;
    match result {
        Ok(r) if r.rows_affected() > 0 => StatusCode::OK,
        _ => StatusCode::NOT_FOUND,
    }
}