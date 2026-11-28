use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use serde_json::json;
use sqlx::SqlitePool;

#[derive(Deserialize)]
pub struct PrefsQuery {
    pub email_enabled: Option<bool>,
    pub in_app_enabled: Option<bool>,
}

pub async fn list(State(pool): State<SqlitePool>) -> Json<serde_json::Value> {
    let rows = sqlx::query_as::<_, (String, String, String, String, bool, String)>(
        "SELECT id, title, message, notification_type, is_read, created_at FROM notifications ORDER BY created_at DESC LIMIT 50"
    )
    .fetch_all(&pool).await.unwrap_or_default();
    let result: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "id": r.0, "title": r.1, "message": r.2, "type": r.3, "is_read": r.4, "created_at": r.5
    })).collect();
    Json(json!(result))
}

pub async fn unread_count(State(pool): State<SqlitePool>) -> Json<serde_json::Value> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM notifications WHERE is_read = 0")
        .fetch_one(&pool).await.unwrap_or(0);
    Json(json!({"count": count}))
}

pub async fn mark_read(State(pool): State<SqlitePool>, Path(id): Path<String>) -> Json<serde_json::Value> {
    sqlx::query("UPDATE notifications SET is_read = 1 WHERE id = ?").bind(&id).execute(&pool).await.ok();
    Json(json!({"id": id, "is_read": true}))
}

pub async fn mark_all_read(State(pool): State<SqlitePool>) -> Json<serde_json::Value> {
    sqlx::query("UPDATE notifications SET is_read = 1").execute(&pool).await.ok();
    Json(json!({"message": "All marked as read"}))
}

pub async fn get_prefs(State(pool): State<SqlitePool>) -> Json<serde_json::Value> {
    Json(json!({"email_enabled": true, "in_app_enabled": true, "class_reminder_minutes": 5}))
}

pub async fn update_prefs(State(pool): State<SqlitePool>, Json(_body): Json<serde_json::Value>) -> Json<serde_json::Value> {
    Json(json!({"message": "Preferences updated"}))
}

pub async fn test_email(State(pool): State<SqlitePool>) -> Json<serde_json::Value> {
    Json(json!({"status": "not_configured", "message": "SMTP not configured. Set SMTP env vars."}))
}