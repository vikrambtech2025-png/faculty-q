use axum::{
    extract::State,
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use sqlx::SqlitePool;
use crate::auth::{create_access_token, create_refresh_token, decode_token, hash_password, verify_password};
use crate::models::{LoginRequest, TokenResponse, User, UserResponse};

#[derive(Deserialize)]
pub struct LoginBody {
    pub email: String,
    pub password: String,
}

pub async fn login(
    State(pool): State<SqlitePool>,
    Json(body): Json<LoginBody>,
) -> Result<Json<TokenResponse>, StatusCode> {
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = ?")
        .bind(&body.email)
        .fetch_optional(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let user = user.ok_or(StatusCode::UNAUTHORIZED)?;
    if !user.is_active { return Err(StatusCode::FORBIDDEN); }
    if !verify_password(&body.password, &user.password_hash) { return Err(StatusCode::UNAUTHORIZED); }

    // Get roles
    let roles: Vec<String> = sqlx::query_scalar(
        "SELECT r.name FROM roles r JOIN user_roles ur ON r.id = ur.role_id WHERE ur.user_id = ?"
    )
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
            is_active: user.is_active,
        },
    }))
}

#[derive(Deserialize)]
pub struct RefreshBody {
    pub refresh_token: String,
}

pub async fn refresh(
    State(pool): State<SqlitePool>,
    Json(body): Json<RefreshBody>,
) -> Result<Json<TokenResponse>, StatusCode> {
    let claims = decode_token(&body.refresh_token).ok_or(StatusCode::UNAUTHORIZED)?;
    if claims.token_type != "refresh" { return Err(StatusCode::UNAUTHORIZED); }

    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = ?")
        .bind(&claims.sub)
        .fetch_optional(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    if !user.is_active { return Err(StatusCode::FORBIDDEN); }

    let roles: Vec<String> = sqlx::query_scalar(
        "SELECT r.name FROM roles r JOIN user_roles ur ON r.id = ur.role_id WHERE ur.user_id = ?"
    )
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
            is_active: user.is_active,
        },
    }))
}

use axum::http::HeaderMap;

pub async fn me(
    State(pool): State<SqlitePool>,
    headers: HeaderMap,
) -> Result<Json<UserResponse>, StatusCode> {
    let auth_header = headers.get("authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let token = auth_header.strip_prefix("Bearer ")
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let claims = crate::auth::decode_token(token).ok_or(StatusCode::UNAUTHORIZED)?;
    if claims.token_type != "access" { return Err(StatusCode::UNAUTHORIZED); }

    let user = sqlx::query_as::<_, crate::models::User>("SELECT * FROM users WHERE id = ?")
        .bind(&claims.sub)
        .fetch_optional(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    if !user.is_active { return Err(StatusCode::FORBIDDEN); }

    let roles: Vec<String> = sqlx::query_scalar(
        "SELECT r.name FROM roles r JOIN user_roles ur ON r.id = ur.role_id WHERE ur.user_id = ?"
    )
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
        is_active: user.is_active,
    }))
}