use sqlx::SqlitePool;
use std::env;

pub type DbPool = SqlitePool;

pub async fn create_pool() -> Result<DbPool, sqlx::Error> {
    use sqlx::sqlite::SqliteConnectOptions;
    use std::str::FromStr;

    let mut database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://facultyq.db".to_string());

    // Accept SQLAlchemy-style relative URLs (sqlite:///./db.sqlite) from shared .env files.
    if database_url.starts_with("sqlite:///./") {
        database_url = format!("sqlite://{}", &database_url["sqlite:///".len()..]);
    }

    let options = SqliteConnectOptions::from_str(&database_url)?
        .create_if_missing(true);

    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;
    Ok(pool)
}

pub async fn seed(pool: &DbPool) -> Result<(), sqlx::Error> {
    // Check if already seeded
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    if count > 0 {
        tracing::info!("Database already seeded");
        return Ok(());
    }

    let now = chrono::Utc::now().to_rfc3339();

    // Roles
    sqlx::query("INSERT OR IGNORE INTO roles (id, name) VALUES (?, ?)").bind("admin-role-id").bind("admin").execute(pool).await?;
    sqlx::query("INSERT OR IGNORE INTO roles (id, name) VALUES (?, ?)").bind("faculty-role-id").bind("faculty").execute(pool).await?;
    sqlx::query("INSERT OR IGNORE INTO roles (id, name) VALUES (?, ?)").bind("student-role-id").bind("student").execute(pool).await?;

    // Department
    sqlx::query("INSERT INTO departments (id, name, code, description) VALUES (?, ?, ?, ?)")
        .bind("dept-cse").bind("Computer Science & Engineering").bind("CSE").bind("CSE Department")
        .execute(pool).await?;

    // Academic year
    sqlx::query("INSERT INTO academic_years (id, name, start_date, end_date) VALUES (?, ?, ?, ?)")
        .bind("ay-2026").bind("2026-2027").bind("2026-07-01").bind("2027-06-30")
        .execute(pool).await?;

    // Semester
    sqlx::query("INSERT INTO semesters (id, academic_year_id, name, start_date, end_date) VALUES (?, ?, ?, ?, ?)")
        .bind("sem-1").bind("ay-2026").bind("Semester 1").bind("2026-07-01").bind("2026-12-31")
        .execute(pool).await?;

    // Class
    sqlx::query("INSERT INTO classes (id, name, department_id, academic_year_id) VALUES (?, ?, ?, ?)")
        .bind("class-cse").bind("B.Tech CSE").bind("dept-cse").bind("ay-2026")
        .execute(pool).await?;

    // Section
    sqlx::query("INSERT INTO sections (id, class_id, name) VALUES (?, ?, ?)")
        .bind("section-a").bind("class-cse").bind("A")
        .execute(pool).await?;

    // Subjects
    for (name, code) in [("Data Structures", "DS"), ("Operating Systems", "OS"), ("Database Management", "DBMS")] {
        let id = format!("subj-{}", code.to_lowercase());
        sqlx::query("INSERT INTO subjects (id, name, code, department_id, credits) VALUES (?, ?, ?, ?, ?)")
            .bind(&id).bind(name).bind(code).bind("dept-cse").bind(4i64)
            .execute(pool).await?;
    }

    // Classrooms
    for (rn, fl) in [("101", 1i64), ("102", 1i64), ("201", 2i64)] {
        let id = format!("room-{}", rn);
        sqlx::query("INSERT INTO classrooms (id, room_number, floor, capacity) VALUES (?, ?, ?, ?)")
            .bind(&id).bind(rn).bind(fl).bind(60i64)
            .execute(pool).await?;
    }

    tracing::info!("Seed data: roles, department, academic year, semester, class, section, subjects, classrooms created");
    tracing::info!("No demo users. Create admin account via API or seed script.");
    Ok(())
}