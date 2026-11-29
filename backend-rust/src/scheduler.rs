use sqlx::SqlitePool;
use tokio_cron_scheduler::{Job, JobScheduler};
use chrono::{Datelike, Utc};

pub async fn start(pool: SqlitePool) {
    let mut sched = JobScheduler::new();

    // 5-min-before-class reminder: runs every minute
    let pool_clone = pool.clone();
    let job1 = Job::new_async("0 * * * * *", move |_uuid, _l| {
        let pool = pool_clone.clone();
        Box::pin(async move {
            tokio::spawn(async move {
                check_upcoming_classes(pool).await;
            });
        })
    })
    .unwrap();
    sched.add(job1).unwrap();

    // Deadline reminder: runs every 15 minutes
    let pool_clone2 = pool.clone();
    let job2 = Job::new_async("0 */15 * * * *", move |_uuid, _l| {
        let pool = pool_clone2.clone();
        Box::pin(async move {
            tokio::spawn(async move {
                check_assignment_deadlines(pool).await;
            });
        })
    })
    .unwrap();
    sched.add(job2).unwrap();

    sched.start();
    tracing::info!("Scheduler started (class reminders every 1min, deadline reminders every 15min)");
}

async fn check_upcoming_classes(pool: SqlitePool) {
    let now = Utc::now();
    let target = now + chrono::Duration::minutes(5);
    let target_time = target.format("%H:%M").to_string();
    let target_day = target.weekday().num_days_from_monday() as i32;

    // Query timetable entries for today
    let entries: Vec<(String, i32, String, String, String, String, String, Option<String>, i32, String)> =
        sqlx::query_as(
            "SELECT te.id, te.period_number, te.start_time, s.name, u.first_name || ' ' || u.last_name, 
                    c.name, sec.name, cr.room_number, cr.floor, t.id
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
        .bind(target_day)
        .fetch_all(&pool)
        .await
        .unwrap_or_default();

    for (entry_id, period, start_time, subject_name, faculty_name, class_name, section, classroom, floor, _tt_id) in entries {
        if start_time == target_time {
            // Get faculty user_id
            let faculty_user_id: Option<String> = sqlx::query_scalar(
                "SELECT u.id FROM users u JOIN faculty_profiles fp ON u.id = fp.user_id JOIN timetables t ON fp.id = t.faculty_id JOIN timetable_entries te ON te.timetable_id = t.id WHERE te.id = ?"
            )
            .bind(&entry_id)
            .fetch_optional(&pool)
            .await
            .unwrap_or(None);

            let classroom = classroom.unwrap_or_else(|| "TBA".to_string());
            let floor_str = floor.to_string();

            let title = format!("Class Reminder: {}", subject_name);
            let message = format!(
                "Faculty: {}\nSubject: {}\nPeriod: {}\nClass: {} - Section {}\nClassroom: {}, Floor: {}\nTime: {}\nYour class starts in 5 minutes.",
                faculty_name, subject_name, period, class_name, section, classroom, floor_str, start_time
            );

            // Notify faculty
            if let Some(uid) = faculty_user_id {
                let idempotency_key = format!("class_reminder_faculty_{}_{}", entry_id, chrono::Utc::now().date_naive());
                // Check duplicate
                let exists: Option<String> = sqlx::query_scalar(
                    "SELECT id FROM notifications WHERE user_id = ? AND reference_id = ? AND notification_type = 'class_reminder'"
                )
                .bind(&uid).bind(&entry_id)
                .fetch_optional(&pool).await.unwrap_or(None);
                if exists.is_none() {
                    let notif_id = uuid::Uuid::new_v4().to_string();
                    let now = chrono::Utc::now().to_rfc3339();
                    sqlx::query("INSERT INTO notifications (id, user_id, title, message, notification_type, reference_id, is_read, created_at) VALUES (?, ?, ?, ?, 'class_reminder', ?, 0, ?)")
                        .bind(&notif_id).bind(&uid).bind(&title).bind(&message).bind(&entry_id).bind(&now)
                        .execute(&pool).await.ok();
                }
            }

            // Notify students
            let student_ids: Vec<String> = sqlx::query_scalar(
                "SELECT sp.user_id FROM student_profiles sp JOIN timetables t ON sp.class_id = t.class_id AND sp.section_id = t.section_id JOIN timetable_entries te ON te.timetable_id = t.id WHERE te.id = ?"
            )
            .bind(&entry_id)
            .fetch_all(&pool)
            .await
            .unwrap_or_default();

            for sid in student_ids {
                let exists: Option<String> = sqlx::query_scalar(
                    "SELECT id FROM notifications WHERE user_id = ? AND reference_id = ? AND notification_type = 'class_reminder'"
                )
                .bind(&sid).bind(&entry_id)
                .fetch_optional(&pool).await.unwrap_or(None);
                if exists.is_none() {
                    let notif_id = uuid::Uuid::new_v4().to_string();
                    let now = chrono::Utc::now().to_rfc3339();
                    sqlx::query("INSERT INTO notifications (id, user_id, title, message, notification_type, reference_id, is_read, created_at) VALUES (?, ?, ?, ?, 'class_reminder', ?, 0, ?)")
                        .bind(&notif_id).bind(&sid).bind(&title).bind(&message).bind(&entry_id).bind(&now)
                        .execute(&pool).await.ok();
                }
            }
            tracing::info!("Sent class reminder for period {} - {}", period, subject_name);
        }
    }
}

async fn check_assignment_deadlines(pool: SqlitePool) {
    let now = Utc::now();
    let assignments: Vec<(String, String, String, String, String, chrono::NaiveDateTime)> = sqlx::query_as(
        "SELECT a.id, a.title, s.name, u.first_name || ' ' || u.last_name, a.deadline, a.faculty_id
         FROM assignments a
         JOIN subjects s ON a.subject_id = s.id
         JOIN faculty_profiles fp ON a.faculty_id = fp.id
         JOIN users u ON fp.user_id = u.id
         WHERE a.is_cancelled = 0"
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    for (aid, title, subject_name, faculty_name, deadline_str, _faculty_id) in assignments {
        if let Ok(deadline) = chrono::NaiveDateTime::parse_from_str(&deadline_str, "%Y-%m-%d %H:%M:%S") {
            for hours_before in [24i64, 12, 1] {
                let reminder_time = deadline - chrono::Duration::hours(hours_before);
                if (reminder_time - now.naive_utc()).num_seconds().abs() < 300 {
                    // Get students in this class
                    let class_id: Option<String> = sqlx::query_scalar(
                        "SELECT class_id FROM assignments WHERE id = ?"
                    )
                    .bind(&aid).fetch_optional(&pool).await.unwrap_or(None);
                    if let Some(cid) = class_id {
                        let student_ids: Vec<String> = sqlx::query_scalar(
                            "SELECT user_id FROM student_profiles WHERE class_id = ?"
                        )
                        .bind(&cid).fetch_all(&pool).await.unwrap_or_default();

                        for sid in student_ids {
                            // Check duplicate
                            let exists: Option<String> = sqlx::query_scalar(
                                "SELECT id FROM notifications WHERE user_id = ? AND reference_id = ? AND notification_type = 'assignment_deadline'"
                            )
                            .bind(&sid).bind(&aid)
                            .fetch_optional(&pool).await.unwrap_or(None);
                            if exists.is_some() { continue; }

                            let msg = format!(
                                "Subject: {}\nFaculty: {}\nDeadline: {}\nTime remaining: {} hour(s)\nStatus: Pending",
                                subject_name, faculty_name, deadline, hours_before
                            );
                            let notif_id = uuid::Uuid::new_v4().to_string();
                            let now_str = chrono::Utc::now().to_rfc3339();
                            sqlx::query("INSERT INTO notifications (id, user_id, title, message, notification_type, reference_id, is_read, created_at) VALUES (?, ?, ?, ?, 'assignment_deadline', ?, 0, ?)")
                                .bind(&notif_id).bind(&sid)
                                .bind(format!("Deadline Reminder: {}", title))
                                .bind(&msg).bind(&aid).bind(&now_str)
                                .execute(&pool).await.ok();
                        }
                        tracing::info!("Sent deadline reminder for {} ({}h before)", title, hours_before);
                    }
                }
            }
        }
    }
}