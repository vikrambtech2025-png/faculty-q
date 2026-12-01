use axum::{
    extract::State,
    http::StatusCode,
    Json,
};
use chrono::Datelike;
use serde_json::json;
use crate::db::{DbPool, rewrite_placeholders};

use crate::auth_middleware::AuthUser;

pub async fn admin(auth: AuthUser, State(pool): State<DbPool>) -> Result<Json<serde_json::Value>, StatusCode> {
    auth.require_role("admin")?;
    let total_faculty: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM faculty_profiles")).fetch_one(&pool).await.unwrap_or(0);
    let total_students: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM student_profiles")).fetch_one(&pool).await.unwrap_or(0);
    let total_users: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM users")).fetch_one(&pool).await.unwrap_or(0);
    let active_timetables: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM timetables WHERE is_active = TRUE")).fetch_one(&pool).await.unwrap_or(0);
    let total_assignments: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM assignments WHERE is_cancelled = FALSE")).fetch_one(&pool).await.unwrap_or(0);
    let pending_subs: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM substitutions WHERE status = 'Pending'")).fetch_one(&pool).await.unwrap_or(0);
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

pub async fn faculty(auth: AuthUser, State(pool): State<DbPool>) -> Result<Json<serde_json::Value>, StatusCode> {
    auth.require_role("faculty")?;
    let faculty_id: String = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM faculty_profiles WHERE user_id = ?"))
        .bind(&auth.user.id).fetch_one(&pool).await.unwrap_or_default();
    let active_assignments: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM assignments WHERE is_cancelled = FALSE AND faculty_id = ?"))
        .bind(&faculty_id).fetch_one(&pool).await.unwrap_or(0);
    let pending_subs: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM substitutions WHERE status = 'Pending' AND original_faculty_id = ?"))
        .bind(&faculty_id).fetch_one(&pool).await.unwrap_or(0);
    let unread: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM notifications WHERE user_id = ? AND is_read = FALSE"))
        .bind(&auth.user.id).fetch_one(&pool).await.unwrap_or(0);
    // Today's classes
    let day_of_week = chrono::Utc::now().weekday().num_days_from_monday() as i32;
    let rows = sqlx::query_as::<_, (i32, String, String, String, String, String)>(
        "SELECT te.period_number, te.start_time, te.end_time, s.name, c.name, sec.name
          FROM timetable_entries te
          JOIN timetables t ON te.timetable_id = t.id
          JOIN subjects s ON t.subject_id = s.id
          JOIN classes c ON t.class_id = c.id
          JOIN sections sec ON t.section_id = sec.id
          WHERE t.faculty_id = (SELECT id FROM faculty_profiles WHERE user_id = ?) AND t.is_active = 1 AND te.day_of_week = ?"
    )
    .bind(&auth.user.id)
    .bind(day_of_week)
    .fetch_all(&pool).await.unwrap_or_default();
    let today_classes: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "period": r.0, "start": r.1, "end": r.2, "subject": r.3, "class": r.4, "section": r.5
    })).collect();
    Ok(Json(json!({
        "faculty_name": format!("{} {}", auth.user.first_name, auth.user.last_name),
        "today_classes": today_classes, "today_count": today_classes.len(),
        "active_assignments": active_assignments, "pending_substitutions": pending_subs,
        "unread_notifications": unread
    })))
}

pub async fn student(auth: AuthUser, State(pool): State<DbPool>) -> Result<Json<serde_json::Value>, StatusCode> {
    auth.require_role("student")?;
    let roll_number: String = sqlx::query_scalar(&rewrite_placeholders("SELECT roll_number FROM student_profiles WHERE user_id = ?"))
        .bind(&auth.user.id).fetch_one(&pool).await.unwrap_or_default();
    let pending: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM assignments a
         WHERE a.is_cancelled = 0
           AND a.class_id = (SELECT class_id FROM student_profiles WHERE user_id = ?)
           AND (a.section_id IS NULL OR a.section_id = (SELECT section_id FROM student_profiles WHERE user_id = ?))"
    )
    .bind(&auth.user.id).bind(&auth.user.id)
    .fetch_one(&pool).await.unwrap_or(0);
    let unread: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM notifications WHERE user_id = ? AND is_read = FALSE"))
        .bind(&auth.user.id).fetch_one(&pool).await.unwrap_or(0);
    // Today's classes
    let day_of_week = chrono::Utc::now().weekday().num_days_from_monday() as i32;
    let rows = sqlx::query_as::<_, (i32, String, String, String, String, String, Option<String>, i64)>(
        "SELECT te.period_number, te.start_time, te.end_time, s.name, u.first_name || ' ' || u.last_name, c.name, cr.room_number, cr.floor
          FROM timetable_entries te
          JOIN timetables t ON te.timetable_id = t.id
          JOIN subjects s ON t.subject_id = s.id
          JOIN faculty_profiles fp ON t.faculty_id = fp.id
          JOIN users u ON fp.user_id = u.id
          JOIN classes c ON t.class_id = c.id
          LEFT JOIN classrooms cr ON te.classroom_id = cr.id
          WHERE t.class_id = (SELECT class_id FROM student_profiles WHERE user_id = ?)
            AND t.section_id = (SELECT section_id FROM student_profiles WHERE user_id = ?)
            AND t.is_active = 1 AND te.day_of_week = ?"
    )
    .bind(&auth.user.id).bind(&auth.user.id).bind(day_of_week)
    .fetch_all(&pool).await.unwrap_or_default();
    let today_classes: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "period": r.0, "start": r.1, "end": r.2, "subject": r.3, "faculty": r.4,
        "class": r.5, "classroom": r.6, "floor": r.7
    })).collect();
    Ok(Json(json!({
        "student_name": format!("{} {}", auth.user.first_name, auth.user.last_name),
        "roll_number": roll_number,
        "today_classes": today_classes, "today_count": today_classes.len(),
        "pending_assignments": pending, "unread_notifications": unread
    })))
}
