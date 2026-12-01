use axum::{
    extract::State,
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use crate::db::{DbPool, rewrite_placeholders};
use crate::auth::{create_access_token, create_refresh_token, decode_token, verify_password};
use crate::models::{TokenResponse, User, UserResponse};

#[derive(Deserialize)]
pub struct LoginBody {
    pub email: String,
    pub password: String,
}

pub async fn login(
    State(pool): State<DbPool>,
    Json(body): Json<LoginBody>,
) -> Result<Json<TokenResponse>, StatusCode> {
    let user = sqlx::query_as::<_, User>(&rewrite_placeholders("SELECT * FROM users WHERE email = ?"))
        .bind(&body.email)
        .fetch_optional(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let user = user.ok_or(StatusCode::UNAUTHORIZED)?;
    if user.is_active == 0 { return Err(StatusCode::FORBIDDEN); }
    if !verify_password(&body.password, &user.password_hash) { return Err(StatusCode::UNAUTHORIZED); }

    // Get roles
    let roles: Vec<String> = sqlx::query_scalar(&rewrite_placeholders(
        "SELECT r.name FROM roles r JOIN user_roles ur ON r.id = ur.role_id WHERE ur.user_id = ?"
    ))
    .bind(&user.id)
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    let access = create_access_token(&user.id, &roles).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let refresh = create_refresh_token(&user.id).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(TokenResponse {
        access_token: access,
        refresh_token: refresh,
        token_type: "bearer".to_string(),
        user: UserResponse {
            id: user.id,
            email: user.email,
            first_name: user.first_name,
            last_name: user.last_name,
            roles,
            is_active: user.is_active != 0,
        },
    }))
}

#[derive(Deserialize)]
pub struct RefreshBody {
    pub refresh_token: String,
}

pub async fn refresh(
    State(pool): State<DbPool>,
    Json(body): Json<RefreshBody>,
) -> Result<Json<TokenResponse>, StatusCode> {
    let claims = decode_token(&body.refresh_token).ok_or(StatusCode::UNAUTHORIZED)?;
    if claims.token_type != "refresh" { return Err(StatusCode::UNAUTHORIZED); }

    let user = sqlx::query_as::<_, User>(&rewrite_placeholders("SELECT * FROM users WHERE id = ?"))
        .bind(&claims.sub)
        .fetch_optional(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    if user.is_active == 0 { return Err(StatusCode::FORBIDDEN); }

    let roles: Vec<String> = sqlx::query_scalar(&rewrite_placeholders(
        "SELECT r.name FROM roles r JOIN user_roles ur ON r.id = ur.role_id WHERE ur.user_id = ?"
    ))
    .bind(&user.id)
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    let access = create_access_token(&user.id, &roles).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let refresh = create_refresh_token(&user.id).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(TokenResponse {
        access_token: access,
        refresh_token: refresh,
        token_type: "bearer".to_string(),
        user: UserResponse {
            id: user.id,
            email: user.email,
            first_name: user.first_name,
            last_name: user.last_name,
            roles,
            is_active: user.is_active != 0,
        },
    }))
}

use axum::http::HeaderMap;

#[derive(Deserialize)]
pub struct SetupBody {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
}

pub async fn setup(
    State(pool): State<DbPool>,
    Json(body): Json<SetupBody>,
) -> Result<Json<TokenResponse>, StatusCode> {
    // Only works if no admin exists
    let admin_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM users u JOIN user_roles ur ON u.id = ur.user_id JOIN roles r ON ur.role_id = r.id WHERE r.name = 'admin'"
    )
    .fetch_one(&pool).await.unwrap_or(0);
    if admin_count > 0 {
        return Err(StatusCode::FORBIDDEN);
    }

    use crate::auth::hash_password;
    let user_id = uuid::Uuid::new_v4().to_string();
    let password_hash = hash_password(&body.password).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(&rewrite_placeholders("INSERT INTO users (id, email, password_hash, first_name, last_name, is_active, is_verified, created_at, updated_at) VALUES (?, ?, ?, ?, ?, TRUE, TRUE, ?, ?)"))
        .bind(&user_id).bind(&body.email).bind(&password_hash).bind(&body.first_name).bind(&body.last_name)
        .bind(&now).bind(&now)
        .execute(&pool).await.map_err(|_| StatusCode::BAD_REQUEST)?;

    let role_id: String = sqlx::query_scalar(&rewrite_placeholders("SELECT id FROM roles WHERE name = 'admin'"))
        .fetch_one(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    sqlx::query(&rewrite_placeholders("INSERT INTO user_roles (user_id, role_id) VALUES (?, ?)"))
        .bind(&user_id).bind(&role_id).execute(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let roles = vec!["admin".to_string()];
    let access = create_access_token(&user_id, &roles).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let refresh = create_refresh_token(&user_id).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(TokenResponse {
        access_token: access,
        refresh_token: refresh,
        token_type: "bearer".to_string(),
        user: UserResponse {
            id: user_id,
            email: body.email,
            first_name: body.first_name,
            last_name: body.last_name,
            roles,
            is_active: true,
        },
    }))
}

pub async fn me(
    State(pool): State<DbPool>,
    headers: HeaderMap,
) -> Result<Json<UserResponse>, StatusCode> {
    let auth_header = headers.get("authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let token = auth_header.strip_prefix("Bearer ")
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let claims = crate::auth::decode_token(token).ok_or(StatusCode::UNAUTHORIZED)?;
    if claims.token_type != "access" { return Err(StatusCode::UNAUTHORIZED); }

    let user = sqlx::query_as::<_, crate::models::User>(&rewrite_placeholders("SELECT * FROM users WHERE id = ?"))
        .bind(&claims.sub)
        .fetch_optional(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    if user.is_active == 0 { return Err(StatusCode::FORBIDDEN); }

    let roles: Vec<String> = sqlx::query_scalar(&rewrite_placeholders(
        "SELECT r.name FROM roles r JOIN user_roles ur ON r.id = ur.role_id WHERE ur.user_id = ?"
    ))
    .bind(&user.id)
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    Ok(Json(UserResponse {
        id: user.id,
        email: user.email,
        first_name: user.first_name,
        last_name: user.last_name,
        roles,
        is_active: user.is_active != 0,
    }))
}