use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use serde_json::json;
use crate::db::{DbPool, rewrite_placeholders};
use crate::auth_middleware::AuthUser;

#[derive(Deserialize)]
pub struct TimetableFilter {
    pub faculty_id: Option<String>,
    pub class_id: Option<String>,
    pub section_id: Option<String>,
}

pub async fn list(
    _auth: AuthUser,
    State(pool): State<DbPool>,
    Query(f): Query<TimetableFilter>,
) -> Json<serde_json::Value> {
    let mut query = String::from(
        "SELECT t.id, u.first_name || ' ' || u.last_name, t.faculty_id, s.name, t.subject_id, c.name, t.class_id, sec.name, t.section_id, t.start_date, t.end_date, t.is_approved, t.version_id FROM timetables t JOIN faculty_profiles fp ON t.faculty_id = fp.id JOIN users u ON fp.user_id = u.id JOIN subjects s ON t.subject_id = s.id JOIN classes c ON t.class_id = c.id JOIN sections sec ON t.section_id = sec.id WHERE t.is_active = 1"
    );
    if f.faculty_id.is_some() { query.push_str(" AND t.faculty_id = ?"); }
    if f.class_id.is_some() { query.push_str(" AND t.class_id = ?"); }
    if f.section_id.is_some() { query.push_str(" AND t.section_id = ?"); }

    let mut q = sqlx::query_as::<_, (String, String, String, String, String, String, String, String, String, String, String, i64, Option<String>)>(&query);
    if let Some(fid) = &f.faculty_id { q = q.bind(fid); }
    if let Some(cid) = &f.class_id { q = q.bind(cid); }
    if let Some(sid) = &f.section_id { q = q.bind(sid); }

    let rows = q.fetch_all(&pool).await.unwrap_or_default();
    let result: Vec<serde_json::Value> = rows.iter().map(|r| json!({
        "id": r.0, "faculty": r.1, "faculty_id": r.2, "subject": r.3, "subject_id": r.4,
        "class": r.5, "class_id": r.6, "section": r.7, "section_id": r.8,
        "start_date": r.9, "end_date": r.10, "is_approved": r.11 != 0, "version": r.12
    })).collect();
    Json(json!(result))
}

pub async fn today(
    _auth: AuthUser,
    State(pool): State<DbPool>,
) -> Json<serde_json::Value> {
    use chrono::Datelike;
    let day_of_week = chrono::Utc::now().weekday().num_days_from_monday() as i32;
    let rows = sqlx::query_as::<_, (i32, String, String, String, String, String, String, Option<String>, i64)>(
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

pub async fn week(
    _auth: AuthUser,
    State(pool): State<DbPool>,
) -> Json<serde_json::Value> {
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
    let mut result: std::collections::HashMap<i32, Vec<serde_json::Value>> = std::collections::HashMap::new();
    for r in &rows {
        result.entry(r.0).or_default().push(json!({
            "period": r.1, "start": r.2, "end": r.3, "subject": r.4, "faculty": r.5,
            "class": r.6, "section": r.7, "classroom": r.8
        }));
    }
    Json(json!(result))
}

pub async fn history(
    _auth: AuthUser,
    State(pool): State<DbPool>,
) -> Json<serde_json::Value> {
    let rows = sqlx::query_as::<_, (String, String, String, String, String, String, String, i64)>(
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
        "start_date": r.5, "end_date": r.6, "is_active": r.7 != 0
    })).collect();
    Json(json!(result))
}

pub async fn upload(
    auth: AuthUser,
    State(pool): State<DbPool>,
    body: String,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let mut conflicts: Vec<String> = Vec::new();
    let mut created_timetables: Vec<String> = Vec::new();

    // Parse CSV
    let mut reader = csv::Reader::from_reader(body.as_bytes());
    let headers = reader.headers().map_err(|_| StatusCode::BAD_REQUEST)?.clone();
    let required = ["faculty_email", "subject_code", "class_name", "section_name", "day", "period", "start_time", "end_time"];
    for col in &required {
        if !headers.iter().any(|h| h == *col) {
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    let mut rows: Vec<std::collections::HashMap<String, String>> = Vec::new();
    for result in reader.records() {
        let record = result.map_err(|_| StatusCode::BAD_REQUEST)?;
        let mut row = std::collections::HashMap::new();
        for (i, field) in record.iter().enumerate() {
            if i < headers.len() {
                row.insert(headers[i].to_string(), field.to_string());
            }
        }
        rows.push(row);
    }

    if rows.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Group by (faculty_email, subject_code, class_name, section_name)
    let mut groups: std::collections::HashMap<String, Vec<std::collections::HashMap<String, String>>> = std::collections::HashMap::new();
    for row in &rows {
        let key = format!("{}|{}|{}|{}", 
            row.get("faculty_email").unwrap_or(&"".to_string()),
            row.get("subject_code").unwrap_or(&"".to_string()),
            row.get("class_name").unwrap_or(&"".to_string()),
            row.get("section_name").unwrap_or(&"".to_string()));
        groups.entry(key).or_default().push(row.clone());
    }

    let day_map: std::collections::HashMap<&str, i32> = [
        ("monday", 0), ("tuesday", 1), ("wednesday", 2), ("thursday", 3),
        ("friday", 4), ("saturday", 5), ("sunday", 6),
    ].iter().cloned().collect();

    for (key, group_rows) in &groups {
        let parts: Vec<&str> = key.split('|').collect();
        if parts.len() < 4 { continue; }
        let faculty_email = parts[0];
        let subject_code = parts[1];
        let class_name = parts[2];
        let section_name = parts[3];

        // Look up faculty
        let faculty_id: Option<String> = sqlx::query_scalar(&rewrite_placeholders("SELECT fp.id FROM faculty_profiles fp JOIN users u ON fp.user_id = u.id WHERE u.email = ?"))
        .bind(faculty_email)
        .fetch_optional(&pool).await.unwrap_or(None);
        let faculty_id = match faculty_id {
            Some(id) => id,
            None => { conflicts.push(format!("Faculty not found: {}", faculty_email)); continue; }
        };

        let subject_id: Option<String> = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM subjects WHERE code = ?"))
            .bind(subject_code).fetch_optional(&pool).await.unwrap_or(None);
        let subject_id = match subject_id {
            Some(id) => id,
            None => { conflicts.push(format!("Subject not found: {}", subject_code)); continue; }
        };

        let class_id: Option<String> = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM classes WHERE name = ?"))
            .bind(class_name).fetch_optional(&pool).await.unwrap_or(None);
        let class_id = match class_id {
            Some(id) => id,
            None => { conflicts.push(format!("Class not found: {}", class_name)); continue; }
        };

        let section_id: Option<String> = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM sections WHERE class_id = ? AND name = ?"))
            .bind(&class_id).bind(section_name).fetch_optional(&pool).await.unwrap_or(None);
        let section_id = match section_id {
            Some(id) => id,
            None => { conflicts.push(format!("Section not found: {} in {}", section_name, class_name)); continue; }
        };

        let semester_id: String = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM semesters LIMIT 1"))
            .fetch_one(&pool).await.unwrap_or_default();

        // Conflict detection
        let mut has_conflict = false;
        for row in group_rows {
            let day_str = row.get("day").unwrap_or(&"".to_string()).to_lowercase();
            let day = match day_map.get(day_str.as_str()) {
                Some(&d) => d,
                None => { conflicts.push(format!("Invalid day: {}", day_str)); has_conflict = true; continue; }
            };
            let period: i32 = row.get("period").unwrap_or(&"0".to_string()).parse().unwrap_or(0);
            // Faculty conflict
            let existing: Option<String> = sqlx::query_scalar(
                "SELECT te.id FROM timetable_entries te JOIN timetables t ON te.timetable_id = t.id WHERE t.faculty_id = ? AND t.is_active = 1 AND te.day_of_week = ? AND te.period_number = ?"
            )
            .bind(&faculty_id).bind(day).bind(period)
            .fetch_optional(&pool).await.unwrap_or(None);
            if existing.is_some() {
                conflicts.push(format!("Faculty already has a class on {} period {}", day_str, period));
                has_conflict = true;
            }
            // Classroom conflict
            let room_no = row.get("classroom").unwrap_or(&"".to_string()).trim().to_string();
            if !room_no.is_empty() {
                let room_id: Option<String> = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM classrooms WHERE room_number = ?"))
                    .bind(&room_no).fetch_optional(&pool).await.unwrap_or(None);
                if let Some(rid) = room_id {
                    let room_conflict: Option<String> = sqlx::query_scalar(
                        "SELECT te.id FROM timetable_entries te JOIN timetables t ON te.timetable_id = t.id WHERE te.classroom_id = ? AND te.day_of_week = ? AND te.period_number = ? AND t.is_active = 1"
                    )
                    .bind(&rid).bind(day).bind(period)
                    .fetch_optional(&pool).await.unwrap_or(None);
                    if room_conflict.is_some() {
                        conflicts.push(format!("Classroom {} already booked on {} period {}", room_no, day_str, period));
                        has_conflict = true;
                    }
                }
            }
        }

        if has_conflict { continue; }

        // Create version
        let version_num: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COALESCE(MAX(version_number), 0) + 1 FROM timetable_versions"))
            .fetch_one(&pool).await.unwrap_or(1);
        let ver_id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();
        sqlx::query(&rewrite_placeholders("INSERT INTO timetable_versions (id, version_number, description, created_at) VALUES (?, ?, ?, ?)"))
            .bind(&ver_id).bind(version_num).bind(format!("Upload by {}", auth.user.email)).bind(&now)
            .execute(&pool).await.ok();

        // Deactivate old timetables
        sqlx::query(&rewrite_placeholders("UPDATE timetables SET is_active = 0 WHERE faculty_id = ? AND class_id = ? AND section_id = ? AND is_active = 1"))
            .bind(&faculty_id).bind(&class_id).bind(&section_id).execute(&pool).await.ok();

        // Create new timetable
        let tt_id = uuid::Uuid::new_v4().to_string();
        let now_date = chrono::Utc::now().date_naive();
        let end_date = (now_date + chrono::Duration::days(180)).to_string();
        let start_date = now_date.to_string();
        sqlx::query(&rewrite_placeholders("INSERT INTO timetables (id, faculty_id, class_id, section_id, subject_id, semester_id, version_id, start_date, end_date, is_active, is_approved, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 1, 0, ?, ?)"))
            .bind(&tt_id).bind(&faculty_id).bind(&class_id).bind(&section_id).bind(&subject_id).bind(&semester_id)
            .bind(&ver_id).bind(&start_date).bind(&end_date).bind(&now).bind(&now)
            .execute(&pool).await.map_err(|_| StatusCode::BAD_REQUEST)?;

        // Create entries
        for row in group_rows {
            let day_str = row.get("day").unwrap_or(&"".to_string()).to_lowercase();
            let day = *day_map.get(day_str.as_str()).unwrap_or(&0);
            let period: i32 = row.get("period").unwrap_or(&"0".to_string()).parse().unwrap_or(0);
            let start_time = row.get("start_time").unwrap_or(&"".to_string()).trim().to_string();
            let end_time = row.get("end_time").unwrap_or(&"".to_string()).trim().to_string();
            let room_no = row.get("classroom").unwrap_or(&"".to_string()).trim().to_string();
            let room_id: Option<String> = if !room_no.is_empty() {
                sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM classrooms WHERE room_number = ?"))
                    .bind(&room_no).fetch_optional(&pool).await.unwrap_or(None)
            } else { None };

            let entry_id = uuid::Uuid::new_v4().to_string();
            sqlx::query(&rewrite_placeholders("INSERT INTO timetable_entries (id, timetable_id, day_of_week, period_number, start_time, end_time, classroom_id) VALUES (?, ?, ?, ?, ?, ?, ?)"))
                .bind(&entry_id).bind(&tt_id).bind(day).bind(period).bind(&start_time).bind(&end_time).bind(&room_id)
                .execute(&pool).await.ok();
        }
        created_timetables.push(tt_id);
    }

    Ok(Json(json!({
        "message": format!("Processed {} rows", rows.len()),
        "timetables_created": created_timetables.len(),
        "conflicts": conflicts,
        "ids": created_timetables,
    })))
}

pub async fn approve(
    auth: AuthUser,
    State(pool): State<DbPool>,
    Path(id): Path<String>,
) -> Result<StatusCode, StatusCode> {
    auth.require_role("admin")?;
    let result = sqlx::query(&rewrite_placeholders("UPDATE timetables SET is_approved = TRUE WHERE id = ?"))
        .bind(&id).execute(&pool).await;
    match result {
        Ok(r) if r.rows_affected() > 0 => Ok(StatusCode::OK),
        _ => Err(StatusCode::NOT_FOUND),
    }
}

pub async fn deactivate(
    auth: AuthUser,
    State(pool): State<DbPool>,
    Path(id): Path<String>,
) -> Result<StatusCode, StatusCode> {
    auth.require_role("faculty")?;
    let result = sqlx::query(&rewrite_placeholders("UPDATE timetables SET is_active = 0 WHERE id = ?"))
        .bind(&id).execute(&pool).await;
    match result {
        Ok(r) if r.rows_affected() > 0 => Ok(StatusCode::OK),
        _ => Err(StatusCode::NOT_FOUND),
    }
}