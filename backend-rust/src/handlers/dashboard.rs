use axum::{extract::State, Json};
use serde_json::json;
use sqlx::SqlitePool;

pub async fn admin(State(pool): State<SqlitePool>) -> Json<serde_json::Value> {
    let total_faculty: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM faculty_profiles").fetch_one(&pool).await.unwrap_or(0);
    let total_students: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM student_profiles").fetch_one(&pool).await.unwrap_or(0);
    let total_users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users").fetch_one(&pool).await.unwrap_or(0);
    let active_timetables: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM timetables WHERE is_active = 1").fetch_one(&pool).await.unwrap_or(0);
    let total_assignments: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM assignments WHERE is_cancelled = 0").fetch_one(&pool).await.unwrap_or(0);
    let pending_subs: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM substitutions WHERE status = 'Pending'").fetch_one(&pool).await.unwrap_or(0);
    Json(json!({
        "total_faculty": total_faculty, "total_students": total_students, "total_users": total_users,
        "active_timetables": active_timetables, "total_assignments": total_assignments,
        "pending_substitutions": pending_subs, "recent_notifications": []
    }))
}

pub async fn faculty(State(pool): State<SqlitePool>) -> Json<serde_json::Value> {
    let active_assignments: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM assignments WHERE is_cancelled = 0").fetch_one(&pool).await.unwrap_or(0);
    let pending_subs: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM substitutions WHERE status = 'Pending'").fetch_one(&pool).await.unwrap_or(0);
    let unread: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM notifications WHERE is_read = 0").fetch_one(&pool).await.unwrap_or(0);
    Json(json!({
        "faculty_name": "Alice Johnson", "today_classes": [], "today_count": 0,
        "active_assignments": active_assignments, "pending_substitutions": pending_subs,
        "unread_notifications": unread
    }))
}

pub async fn student(State(pool): State<SqlitePool>) -> Json<serde_json::Value> {
    let pending: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM assignments WHERE is_cancelled = 0").fetch_one(&pool).await.unwrap_or(0);
    let unread: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM notifications WHERE is_read = 0").fetch_one(&pool).await.unwrap_or(0);
    Json(json!({
        "student_name": "Charlie Brown", "roll_number": "STU001",
        "today_classes": [], "today_count": 0,
        "pending_assignments": pending, "unread_notifications": unread
    }))
}