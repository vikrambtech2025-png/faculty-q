use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use serde_json::json;
use crate::db::{DbPool, rewrite_placeholders};
use crate::auth_middleware::AuthUser;

#[derive(Deserialize)]
pub struct PrefsQuery {
    pub email_enabled: Option<bool>,
    pub in_app_enabled: Option<bool>,
}

pub async fn list(auth: AuthUser, State(pool): State<DbPool>) -> Json<serde_json::Value> {
    let rows = sqlx::query_as::<_, (String, String, String, String, i64, String)>(
        "SELECT id, title, message, notification_type, is_read, created_at FROM notifications WHERE user_id = ? ORDER BY created_at DESC LIMIT 50"
    )
    .bind(&auth.user.id)
    .fetch_all(&pool).await.unwrap_or_default();
    let result: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "id": r.0, "title": r.1, "message": r.2, "type": r.3, "is_read": r.4 != 0, "created_at": r.5
    })).collect();
    Json(json!(result))
}

pub async fn unread_count(auth: AuthUser, State(pool): State<DbPool>) -> Json<serde_json::Value> {
    let count: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM notifications WHERE user_id = ? AND is_read = FALSE"))
        .bind(&auth.user.id).fetch_one(&pool).await.unwrap_or(0);
    Json(json!({"count": count}))
}

pub async fn mark_read(auth: AuthUser, State(pool): State<DbPool>, Path(id): Path<String>) -> Json<serde_json::Value> {
    sqlx::query(&rewrite_placeholders("UPDATE notifications SET is_read = TRUE WHERE id = ? AND user_id = ?"))
        .bind(&id).bind(&auth.user.id).execute(&pool).await.ok();
    Json(json!({"id": id, "is_read": true}))
}

pub async fn mark_all_read(auth: AuthUser, State(pool): State<DbPool>) -> Json<serde_json::Value> {
    sqlx::query(&rewrite_placeholders("UPDATE notifications SET is_read = TRUE WHERE user_id = ?"))
        .bind(&auth.user.id).execute(&pool).await.ok();
    Json(json!({"message": "All marked as read"}))
}

pub async fn get_prefs(auth: AuthUser, State(pool): State<DbPool>) -> Json<serde_json::Value> {
    // Try to get existing prefs, or return defaults
    let row = sqlx::query_as::<_, (i64, i64, i64)>(
        "SELECT email_enabled, in_app_enabled, class_reminder_minutes FROM notification_preferences WHERE user_id = ?"
    )
    .bind(&auth.user.id)
    .fetch_optional(&pool).await.unwrap_or(None);
    match row {
        Some(r) => Json(json!({"email_enabled": r.0 != 0, "in_app_enabled": r.1 != 0, "class_reminder_minutes": r.2})),
        None => Json(json!({"email_enabled": true, "in_app_enabled": true, "class_reminder_minutes": 5})),
    }
}

pub async fn update_prefs(auth: AuthUser, State(pool): State<DbPool>, Query(q): Query<PrefsQuery>) -> Json<serde_json::Value> {
    // Upsert
    let existing: Option<String> = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM notification_preferences WHERE user_id = ?"))
        .bind(&auth.user.id).fetch_optional(&pool).await.unwrap_or(None);
    if existing.is_none() {
        let id = uuid::Uuid::new_v4().to_string();
        sqlx::query(&rewrite_placeholders("INSERT INTO notification_preferences (id, user_id, email_enabled, in_app_enabled, class_reminder_minutes, deadline_reminder_hours) VALUES (?, ?, 1, 1, 5, '24,12,1')"))
            .bind(&id).bind(&auth.user.id).execute(&pool).await.ok();
    }
    if let Some(v) = q.email_enabled {
        sqlx::query(&rewrite_placeholders("UPDATE notification_preferences SET email_enabled = ? WHERE user_id = ?"))
            .bind(v as i64).bind(&auth.user.id).execute(&pool).await.ok();
    }
    if let Some(v) = q.in_app_enabled {
        sqlx::query(&rewrite_placeholders("UPDATE notification_preferences SET in_app_enabled = ? WHERE user_id = ?"))
            .bind(v as i64).bind(&auth.user.id).execute(&pool).await.ok();
    }
    Json(json!({"message": "Preferences updated"}))
}

pub async fn test_email(auth: AuthUser, State(_pool): State<DbPool>) -> Json<serde_json::Value> {
    let smtp_host = std::env::var("SMTP_HOST").unwrap_or_default();
    if smtp_host.trim().is_empty() {
        return Json(json!({
            "status": "not_configured",
            "message": "SMTP not configured. Set SMTP_HOST, SMTP_PORT, SMTP_USER, SMTP_PASSWORD env vars."
        }));
    }
    let body = crate::email::html_wrapper(
        "Test Email",
        "<p>This is a test email from FACULTY Q. If you received this, email is configured correctly.</p>",
    );
    let success = crate::email::send_email(
        &auth.user.email,
        "FACULTY Q - Test Email",
        &body,
        true,
    );
    Json(json!({
        "status": if success { "sent" } else { "failed" },
        "message": if success { "Test email sent" } else { "Failed to send. Check SMTP credentials and logs." }
    }))
}