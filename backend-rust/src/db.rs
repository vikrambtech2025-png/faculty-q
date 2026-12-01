use sqlx::any::{install_default_drivers, AnyConnectOptions, AnyPoolOptions};
use std::env;
use std::str::FromStr;
use std::time::Duration;

pub type DbPool = sqlx::AnyPool;
pub type DbRow = sqlx::any::AnyRow;

pub fn is_postgres() -> bool {
    env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://facultyq.db".to_string())
        .starts_with("postgres")
}

fn normalized_database_url() -> String {
    let mut database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://facultyq.db".to_string());

    // Accept SQLAlchemy-style relative URLs (sqlite:///./db.sqlite) from shared .env files.
    if database_url.starts_with("sqlite:///./") {
        database_url = format!("sqlite://{}", &database_url["sqlite:///".len()..]);
    }
    database_url
}

pub async fn create_pool() -> Result<DbPool, sqlx::Error> {
    install_default_drivers();
    let database_url = normalized_database_url();
    let options = AnyConnectOptions::from_str(&database_url)?;

    let max_connections: u32 = env::var("DB_MAX_CONNECTIONS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(if database_url.starts_with("postgres") { 20 } else { 5 });
    let min_connections: u32 = env::var("DB_MIN_CONNECTIONS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(if database_url.starts_with("postgres") { 2 } else { 0 });
    let acquire_timeout_secs: u64 = env::var("DB_ACQUIRE_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(5);
    let idle_timeout_secs: u64 = env::var("DB_IDLE_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(300);
    let max_lifetime_secs: u64 = env::var("DB_MAX_LIFETIME_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1800);

    let pool = AnyPoolOptions::new()
        .max_connections(max_connections)
        .min_connections(min_connections)
        .acquire_timeout(Duration::from_secs(acquire_timeout_secs))
        .idle_timeout(Duration::from_secs(idle_timeout_secs))
        .max_lifetime(Duration::from_secs(max_lifetime_secs))
        .connect_with(options)
        .await?;

    if database_url.starts_with("sqlite") {
        sqlx::query(&rewrite_placeholders("PRAGMA journal_mode=WAL;")).execute(&pool).await.ok();
        sqlx::query(&rewrite_placeholders("PRAGMA busy_timeout=5000;")).execute(&pool).await.ok();
        sqlx::query(&rewrite_placeholders("PRAGMA foreign_keys=ON;")).execute(&pool).await.ok();
    }

    Ok(pool)
}

pub fn rewrite_placeholders(sql: &str) -> String {
    if !is_postgres() {
        return sql.to_string();
    }
    let mut out = String::with_capacity(sql.len() + 8);
    let mut n = 1usize;
    for ch in sql.chars() {
        if ch == '?' {
            out.push('$');
            out.push_str(&n.to_string());
            n += 1;
        } else {
            out.push(ch);
        }
    }
    out
}

pub async fn migrate(pool: &DbPool) -> Result<(), sqlx::Error> {
    if is_postgres() {
        sqlx::migrate!("./migrations_postgres").run(pool).await?;
    } else {
        sqlx::migrate!("./migrations").run(pool).await?;
    }
    Ok(())
}

pub async fn seed(pool: &DbPool) -> Result<(), sqlx::Error> {
    let count: i64 = sqlx::query_scalar(&rewrite_placeholders("SELECT COUNT(*) FROM users"))
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    if count > 0 {
        tracing::info!("Database already seeded");
        return Ok(());
    }

    let insert_ignore = if is_postgres() {
        "INSERT INTO roles (id, name) VALUES ($1, $2) ON CONFLICT (id) DO NOTHING"
    } else {
        "INSERT OR IGNORE INTO roles (id, name) VALUES (?, ?)"
    };

    for (id, name) in [("admin-role-id", "admin"), ("faculty-role-id", "faculty"), ("student-role-id", "student")] {
        sqlx::query(insert_ignore).bind(id).bind(name).execute(pool).await?;
    }

    let conflict = if is_postgres() { " ON CONFLICT (id) DO NOTHING" } else { "" };
    let ins = |sql: &str| if is_postgres() { rewrite_placeholders(&format!("{sql}{conflict}")) } else { format!("INSERT OR IGNORE {}", &sql["INSERT ".len()..]) };
    sqlx::query(&ins("INSERT INTO departments (id, name, code, description) VALUES (?, ?, ?, ?)"))
        .bind("dept-cse").bind("Computer Science & Engineering").bind("CSE").bind("CSE Department").execute(pool).await?;
    sqlx::query(&ins("INSERT INTO academic_years (id, name, start_date, end_date) VALUES (?, ?, ?, ?)"))
        .bind("ay-2026").bind("2026-2027").bind("2026-07-01").bind("2027-06-30").execute(pool).await?;
    sqlx::query(&ins("INSERT INTO semesters (id, academic_year_id, name, start_date, end_date) VALUES (?, ?, ?, ?, ?)"))
        .bind("sem-1").bind("ay-2026").bind("Semester 1").bind("2026-07-01").bind("2026-12-31").execute(pool).await?;
    sqlx::query(&ins("INSERT INTO classes (id, name, department_id, academic_year_id) VALUES (?, ?, ?, ?)"))
        .bind("class-cse").bind("B.Tech CSE").bind("dept-cse").bind("ay-2026").execute(pool).await?;
    sqlx::query(&ins("INSERT INTO sections (id, class_id, name) VALUES (?, ?, ?)"))
        .bind("section-a").bind("class-cse").bind("A").execute(pool).await?;
    for (name, code) in [("Data Structures", "DS"), ("Operating Systems", "OS"), ("Database Management", "DBMS")] {
        let id = format!("subj-{}", code.to_lowercase());
        sqlx::query(&ins("INSERT INTO subjects (id, name, code, department_id, credits) VALUES (?, ?, ?, ?, ?)"))
            .bind(&id).bind(name).bind(code).bind("dept-cse").bind(4i64).execute(pool).await?;
    }
    for (rn, fl) in [("101", 1i64), ("102", 1i64), ("201", 2i64)] {
        let id = format!("room-{}", rn);
        sqlx::query(&ins("INSERT INTO classrooms (id, room_number, floor, capacity) VALUES (?, ?, ?, ?)"))
            .bind(&id).bind(rn).bind(fl).bind(60i64).execute(pool).await?;
    }

    tracing::info!("Seed data: roles, department, academic year, semester, class, section, subjects, classrooms created");
    tracing::info!("No demo users. Create admin account via API or seed script.");
    Ok(())
}
