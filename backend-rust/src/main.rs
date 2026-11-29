mod auth;
mod auth_middleware;
mod db;
mod email;
mod handlers;
mod models;
mod scheduler;

use axum::{
    routing::{get, post, put, delete},
    Router,
};
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use axum::Json;

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status": "ok"}))
}

#[cfg(test)]
mod tests {
    use crate::auth;

    #[test]
    fn test_password_hash_roundtrip() {
        let hash = auth::hash_password("admin123").unwrap();
        assert!(auth::verify_password("admin123", &hash));
        assert!(!auth::verify_password("wrong-password", &hash));
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    dotenvy::dotenv().ok();

    let pool = db::create_pool().await.expect("Failed to create DB pool");

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    // Seed data
    db::seed(&pool).await.expect("Failed to seed data");

    // Start scheduler
    scheduler::start(pool.clone()).await;

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/", get(|| async { "FACULTY Q API" }))
        .route("/health", get(health))
        // Auth
        .route("/api/auth/setup", post(handlers::auth::setup))
        .route("/api/auth/login", post(handlers::auth::login))
        .route("/api/auth/refresh", post(handlers::auth::refresh))
        .route("/api/auth/me", get(handlers::auth::me))
        // Admin
        .route("/api/admin/dashboard", get(handlers::admin::dashboard))
        .route("/api/admin/faculty", get(handlers::admin::list_faculty))
        .route("/api/admin/faculty", post(handlers::admin::create_faculty))
        .route("/api/admin/students", get(handlers::admin::list_students))
        .route("/api/admin/students", post(handlers::admin::create_student))
        // Timetable
        .route("/api/timetables", get(handlers::timetable::list))
        .route("/api/timetables/today", get(handlers::timetable::today))
        .route("/api/timetables/week", get(handlers::timetable::week))
        .route("/api/timetables/history", get(handlers::timetable::history))
        .route("/api/timetables/upload", post(handlers::timetable::upload))
        .route("/api/timetables/{id}/approve", put(handlers::timetable::approve))
        .route("/api/timetables/{id}/deactivate", put(handlers::timetable::deactivate))
        // Substitution
        .route("/api/substitutions/available-faculty", get(handlers::substitution::available_faculty))
        .route("/api/substitutions", get(handlers::substitution::list))
        .route("/api/substitutions", post(handlers::substitution::create))
        .route("/api/substitutions/{id}/approve", put(handlers::substitution::approve))
        .route("/api/substitutions/{id}/reject", put(handlers::substitution::reject))
        // Assignment
        .route("/api/assignments", get(handlers::assignment::list))
        .route("/api/assignments", post(handlers::assignment::create))
        .route("/api/assignments/student", get(handlers::assignment::student_list))
        .route("/api/assignments/{id}", put(handlers::assignment::update))
        .route("/api/assignments/{id}", delete(handlers::assignment::delete))
        .route("/api/assignments/{id}/submit", post(handlers::assignment::submit))
        .route("/api/assignments/{id}/submissions", get(handlers::assignment::list_submissions))
        .route("/api/assignments/submissions/{id}/grade", put(handlers::assignment::grade))
        .route("/api/assignments/projects", get(handlers::assignment::list_projects))
        .route("/api/assignments/projects", post(handlers::assignment::create_project))
        // Notification
        .route("/api/notifications", get(handlers::notification::list))
        .route("/api/notifications/unread-count", get(handlers::notification::unread_count))
        .route("/api/notifications/{id}/read", put(handlers::notification::mark_read))
        .route("/api/notifications/read-all", put(handlers::notification::mark_all_read))
        .route("/api/notifications/preferences", get(handlers::notification::get_prefs))
        .route("/api/notifications/preferences", put(handlers::notification::update_prefs))
        .route("/api/notifications/test-email", post(handlers::notification::test_email))
        // Dashboard
        .route("/api/dashboard/admin", get(handlers::dashboard::admin))
        .route("/api/dashboard/faculty", get(handlers::dashboard::faculty))
        .route("/api/dashboard/student", get(handlers::dashboard::student))
        .layer(cors)
        .with_state(pool);

    let addr: SocketAddr = "0.0.0.0:8000".parse().unwrap();
    tracing::info!("FACULTY Q Rust backend running on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}