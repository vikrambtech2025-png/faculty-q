use sqlx::SqlitePool;
use std::env;

pub type DbPool = SqlitePool;

pub async fn create_pool() -> Result<DbPool, sqlx::Error> {
    use sqlx::sqlite::SqliteConnectOptions;
    use std::str::FromStr;

    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://facultyq.db".to_string());

    let options = SqliteConnectOptions::from_str(&database_url)?
        .create_if_missing(true);

    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;
    Ok(pool)
}

pub async fn seed(pool: &DbPool) -> Result<(), sqlx::Error> {
    use sqlx::Row;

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

    // Roles (INSERT OR IGNORE since migration may have already inserted them)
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

    // Admin user
    let admin_hash = crate::auth::hash_password("admin123").unwrap();
    sqlx::query("INSERT INTO users (id, email, password_hash, first_name, last_name, is_active, is_verified, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")
        .bind("user-admin").bind("admin@facultyq.com").bind(&admin_hash).bind("Admin").bind("User")
        .bind(1i64).bind(1i64).bind(&now).bind(&now)
        .execute(pool).await?;
    sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES (?, ?)").bind("user-admin").bind("admin-role-id").execute(pool).await?;

    // Faculty users
    for (i, (fname, lname, emp)) in [("Alice", "Johnson", "FAC001"), ("Bob", "Smith", "FAC002")].iter().enumerate() {
        let uid = format!("user-faculty{}", i + 1);
        let fid = format!("faculty{}", i + 1);
        let email = format!("faculty{}@facultyq.com", i + 1);
        let hash = crate::auth::hash_password("faculty123").unwrap();
        sqlx::query("INSERT INTO users (id, email, password_hash, first_name, last_name, is_active, is_verified, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")
            .bind(&uid).bind(&email).bind(&hash).bind(fname).bind(lname)
            .bind(1i64).bind(1i64).bind(&now).bind(&now)
            .execute(pool).await?;
        sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES (?, ?)").bind(&uid).bind("faculty-role-id").execute(pool).await?;
        sqlx::query("INSERT INTO faculty_profiles (id, user_id, employee_id, department_id, designation, qualification) VALUES (?, ?, ?, ?, ?, ?)")
            .bind(&fid).bind(&uid).bind(emp).bind("dept-cse").bind("Assistant Professor").bind("Ph.D")
            .execute(pool).await?;
    }

    // Student users
    for (i, (fname, lname, roll)) in [("Charlie", "Brown", "STU001"), ("Diana", "Prince", "STU002"), ("Evan", "Wright", "STU003")].iter().enumerate() {
        let uid = format!("user-student{}", i + 1);
        let sid = format!("student{}", i + 1);
        let email = format!("student{}@facultyq.com", i + 1);
        let hash = crate::auth::hash_password("student123").unwrap();
        sqlx::query("INSERT INTO users (id, email, password_hash, first_name, last_name, is_active, is_verified, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")
            .bind(&uid).bind(&email).bind(&hash).bind(fname).bind(lname)
            .bind(1i64).bind(1i64).bind(&now).bind(&now)
            .execute(pool).await?;
        sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES (?, ?)").bind(&uid).bind("student-role-id").execute(pool).await?;
        sqlx::query("INSERT INTO student_profiles (id, user_id, roll_number, class_id, section_id, semester_id, enrollment_date) VALUES (?, ?, ?, ?, ?, ?, ?)")
            .bind(&sid).bind(&uid).bind(roll).bind("class-cse").bind("section-a").bind("sem-1").bind(&now)
            .execute(pool).await?;
    }

    tracing::info!("Seed data created: admin@facultyq.com/admin123, faculty1@facultyq.com/faculty123, student1@facultyq.com/student123");
    Ok(())
}