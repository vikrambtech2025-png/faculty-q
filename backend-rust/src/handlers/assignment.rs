use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use serde_json::json;
use crate::db::{DbPool, rewrite_placeholders};

use crate::auth_middleware::AuthUser;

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

fn parse_deadline(value: &str) -> Result<chrono::NaiveDateTime, StatusCode> {
    chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S"))
        .map_err(|_| StatusCode::BAD_REQUEST)
}

async fn assert_assignment_owner(
    pool: &DbPool,
    auth: &AuthUser,
    assignment_id: &str,
) -> Result<(), StatusCode> {
    auth.require_role("faculty")?;
    let faculty_id: String = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM faculty_profiles WHERE user_id = ?"))
        .bind(&auth.user.id)
        .fetch_one(pool)
        .await
        .map_err(|_| StatusCode::FORBIDDEN)?;
    let owner: Option<String> = sqlx::query_scalar(&rewrite_placeholders("SELECT faculty_id FROM assignments WHERE id = ?"))
        .bind(assignment_id)
        .fetch_optional(pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if owner.as_deref() == Some(faculty_id.as_str()) {
        Ok(())
    } else {
        Err(StatusCode::FORBIDDEN)
    }
}

pub async fn list(
    auth: AuthUser,
    State(pool): State<DbPool>,
) -> Json<serde_json::Value> {
    type AssignmentRow = (String, String, String, String, String, String, String);
    const BASE: &str = "SELECT a.id, a.title, s.name, a.deadline, u.first_name || ' ' || u.last_name, c.name, a.faculty_id
          FROM assignments a
          JOIN subjects s ON a.subject_id = s.id
          JOIN classes c ON a.class_id = c.id
          JOIN faculty_profiles fp ON a.faculty_id = fp.id
          JOIN users u ON fp.user_id = u.id
          WHERE a.is_cancelled = 0";

    let rows = if auth.has_role("faculty") {
        sqlx::query_as::<_, AssignmentRow>(&format!(
            "{BASE} AND a.faculty_id = (SELECT id FROM faculty_profiles WHERE user_id = ?)"
        ))
        .bind(&auth.user.id)
        .fetch_all(&pool)
        .await
    } else if auth.has_role("student") {
        sqlx::query_as::<_, AssignmentRow>(&format!(
            "{BASE} AND a.class_id = (SELECT class_id FROM student_profiles WHERE user_id = ?)
             AND (a.section_id IS NULL OR a.section_id = (SELECT section_id FROM student_profiles WHERE user_id = ?))"
        ))
        .bind(&auth.user.id)
        .bind(&auth.user.id)
        .fetch_all(&pool)
        .await
    } else if auth.has_role("admin") {
        sqlx::query_as::<_, AssignmentRow>(BASE)
            .fetch_all(&pool)
            .await
    } else {
        Ok(Vec::new())
    }
    .unwrap_or_default();

    let result: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "id": r.0, "title": r.1, "subject": r.2, "deadline": r.3,
        "faculty": r.4, "class": r.5
    })).collect();
    Json(json!(result))
}

pub async fn create(
    auth: AuthUser,
    State(pool): State<DbPool>,
    Json(body): Json<CreateAssignmentBody>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    auth.require_role("faculty")?;
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let faculty_id: String = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM faculty_profiles WHERE user_id = ?"))
        .bind(&auth.user.id)
        .fetch_one(&pool)
        .await
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let deadline = parse_deadline(&body.deadline)?;
    sqlx::query(&rewrite_placeholders("INSERT INTO assignments (id, title, description, subject_id, class_id, section_id, faculty_id, deadline, attachments, is_cancelled, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 0, ?, ?)"))
        .bind(&id).bind(&body.title).bind(&body.description).bind(&body.subject_id)
        .bind(&body.class_id).bind(&body.section_id).bind(&faculty_id)
        .bind(deadline.to_string()).bind(&body.attachments).bind(&now).bind(&now)
        .execute(&pool).await.map_err(|_| StatusCode::BAD_REQUEST)?;
    Ok(Json(json!({"id": id, "title": body.title})))
}

pub async fn student_list(
    auth: AuthUser,
    State(pool): State<DbPool>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    auth.require_role("student")?;
    let (class_id, section_id): (String, String) =
        sqlx::query_as(&rewrite_placeholders("SELECT class_id, section_id FROM student_profiles WHERE user_id = ?"))
            .bind(&auth.user.id)
            .fetch_one(&pool)
            .await
            .map_err(|_| StatusCode::BAD_REQUEST)?;
    let rows = sqlx::query_as::<_, (String, String, String, String, String)>(
        "SELECT a.id, a.title, s.name, a.deadline, u.first_name || ' ' || u.last_name
          FROM assignments a
          JOIN subjects s ON a.subject_id = s.id
          JOIN faculty_profiles fp ON a.faculty_id = fp.id
          JOIN users u ON fp.user_id = u.id
          WHERE a.is_cancelled = 0 AND a.class_id = ?
            AND (a.section_id IS NULL OR a.section_id = ?)"
    )
    .bind(&class_id)
    .bind(&section_id)
    .fetch_all(&pool).await.unwrap_or_default();
    let now = chrono::Utc::now().naive_utc();
    let result: Vec<serde_json::Value> = rows.iter().map(|r| {
        let overdue = parse_deadline(&r.3).map(|d| d < now).unwrap_or(false);
        json!({
            "id": r.0, "title": r.1, "subject": r.2, "deadline": r.3,
            "faculty": r.4, "status": if overdue { "Overdue" } else { "Pending" }
        })
    }).collect();
    Ok(Json(json!(result)))
}

pub async fn update(
    auth: AuthUser,
    State(pool): State<DbPool>, Path(id): Path<String>, Json(body): Json<CreateAssignmentBody>,
) -> Result<StatusCode, StatusCode> {
    assert_assignment_owner(&pool, &auth, &id).await?;
    let deadline = parse_deadline(&body.deadline)?;
    let result = sqlx::query(&rewrite_placeholders("UPDATE assignments SET title = ?, description = ?, deadline = ?, updated_at = ? WHERE id = ?"))
        .bind(&body.title).bind(&body.description).bind(deadline.to_string())
        .bind(chrono::Utc::now().to_rfc3339()).bind(&id)
        .execute(&pool).await;
    match result { Ok(r) if r.rows_affected() > 0 => Ok(StatusCode::OK), _ => Err(StatusCode::NOT_FOUND) }
}

pub async fn delete(
    auth: AuthUser,
    State(pool): State<DbPool>, Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    assert_assignment_owner(&pool, &auth, &id).await?;
    let result = sqlx::query(&rewrite_placeholders("UPDATE assignments SET is_cancelled = 1, updated_at = ? WHERE id = ?"))
        .bind(chrono::Utc::now().to_rfc3339()).bind(&id)
        .execute(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }
    Ok(Json(json!({"message": "Assignment cancelled"})))
}

pub async fn submit(
    auth: AuthUser,
    State(pool): State<DbPool>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    auth.require_role("student")?;
    let student_id: String = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM student_profiles WHERE user_id = ?"))
        .bind(&auth.user.id)
        .fetch_one(&pool)
        .await
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let active: Option<String> = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM assignments WHERE id = ? AND is_cancelled = 0"))
        .bind(&id)
        .fetch_optional(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if active.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }
    let sid = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query(&rewrite_placeholders("INSERT INTO assignment_submissions (id, assignment_id, student_id, submitted_at, status) VALUES (?, ?, ?, ?, 'Submitted')"))
        .bind(&sid).bind(&id).bind(&student_id).bind(&now)
        .execute(&pool).await.map_err(|_| StatusCode::BAD_REQUEST)?;
    Ok(Json(json!({"id": sid, "status": "Submitted"})))
}

pub async fn list_submissions(
    auth: AuthUser,
    State(pool): State<DbPool>, Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    assert_assignment_owner(&pool, &auth, &id).await?;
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
    Ok(Json(json!(result)))
}

pub async fn grade(
    auth: AuthUser,
    State(pool): State<DbPool>, Path(id): Path<String>, Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    auth.require_role("faculty")?;
    let faculty_id: String = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM faculty_profiles WHERE user_id = ?"))
        .bind(&auth.user.id).fetch_one(&pool).await.map_err(|_| StatusCode::FORBIDDEN)?;
    let owner: Option<String> = sqlx::query_scalar(
        "SELECT a.faculty_id FROM assignments a JOIN assignment_submissions s ON s.assignment_id = a.id WHERE s.id = ?"
    )
    .bind(&id).fetch_optional(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if owner.as_deref() != Some(faculty_id.as_str()) {
        return Err(StatusCode::FORBIDDEN);
    }
    let grade = body.get("grade").and_then(|v| v.as_str()).ok_or(StatusCode::BAD_REQUEST)?;
    let feedback = body.get("feedback").and_then(|v| v.as_str());
    sqlx::query(&rewrite_placeholders("UPDATE assignment_submissions SET grade = ?, feedback = ?, status = 'Completed' WHERE id = ?"))
        .bind(grade).bind(feedback).bind(&id).execute(&pool).await.ok();
    Ok(Json(json!({"id": id, "grade": grade, "status": "Completed"})))
}

pub async fn list_projects(
    auth: AuthUser,
    State(pool): State<DbPool>,
) -> Json<serde_json::Value> {
    type ProjectRow = (String, String, String, String);
    const BASE: &str = "SELECT p.id, p.title, s.name, p.deadline FROM projects p JOIN subjects s ON p.subject_id = s.id WHERE p.is_cancelled = 0";
    let rows = if auth.has_role("faculty") {
        sqlx::query_as::<_, ProjectRow>(&format!("{BASE} AND p.faculty_id = (SELECT id FROM faculty_profiles WHERE user_id = ?)"))
            .bind(&auth.user.id).fetch_all(&pool).await
    } else if auth.has_role("student") {
        sqlx::query_as::<_, ProjectRow>(&format!("{BASE} AND p.class_id = (SELECT class_id FROM student_profiles WHERE user_id = ?)"))
            .bind(&auth.user.id).fetch_all(&pool).await
    } else if auth.has_role("admin") {
        sqlx::query_as::<_, ProjectRow>(BASE).fetch_all(&pool).await
    } else {
        Ok(Vec::new())
    }
    .unwrap_or_default();
    let result: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "id": r.0, "title": r.1, "subject": r.2, "deadline": r.3
    })).collect();
    Json(json!(result))
}

pub async fn create_project(
    auth: AuthUser,
    State(pool): State<DbPool>,
    Json(body): Json<CreateAssignmentBody>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    auth.require_role("faculty")?;
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let faculty_id: String = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM faculty_profiles WHERE user_id = ?"))
        .bind(&auth.user.id).fetch_one(&pool).await.map_err(|_| StatusCode::BAD_REQUEST)?;
    let deadline = parse_deadline(&body.deadline)?;
    sqlx::query(&rewrite_placeholders("INSERT INTO projects (id, title, description, subject_id, class_id, faculty_id, deadline, attachments, is_cancelled, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, 0, ?)"))
        .bind(&id).bind(&body.title).bind(&body.description).bind(&body.subject_id)
        .bind(&body.class_id).bind(&faculty_id).bind(deadline.to_string()).bind(&body.attachments).bind(&now)
        .execute(&pool).await.map_err(|_| StatusCode::BAD_REQUEST)?;
    Ok(Json(json!({"id": id, "title": body.title})))
}
