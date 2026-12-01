use axum::{
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
};
use crate::db::{rewrite_placeholders, DbPool};
use crate::auth::decode_token;
use crate::models::User;

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user: User,
    pub roles: Vec<String>,
}

impl FromRequestParts<DbPool> for AuthUser {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, state: &DbPool) -> Result<Self, Self::Rejection> {
        let auth_header = parts.headers.get("authorization")
            .and_then(|v| v.to_str().ok())
            .ok_or(StatusCode::UNAUTHORIZED)?;
        let token = auth_header.strip_prefix("Bearer ")
            .ok_or(StatusCode::UNAUTHORIZED)?;
        let claims = decode_token(token).ok_or(StatusCode::UNAUTHORIZED)?;
        if claims.token_type != "access" {
            return Err(StatusCode::UNAUTHORIZED);
        }

        let user = sqlx::query_as::<_, User>(&rewrite_placeholders("SELECT * FROM users WHERE id = ?"))
            .bind(&claims.sub)
            .fetch_optional(state)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .ok_or(StatusCode::UNAUTHORIZED)?;

        if user.is_active == 0 {
            return Err(StatusCode::FORBIDDEN);
        }

        let roles: Vec<String> = sqlx::query_scalar(&rewrite_placeholders("SELECT r.name FROM roles r JOIN user_roles ur ON r.id = ur.role_id WHERE ur.user_id = ?"))
        .bind(&user.id)
        .fetch_all(state)
        .await
        .unwrap_or_default();

        Ok(AuthUser { user, roles })
    }
}

impl AuthUser {
    pub fn has_role(&self, role: &str) -> bool {
        self.roles.iter().any(|r| r == role)
    }

    pub fn require_role(&self, role: &str) -> Result<(), StatusCode> {
        if self.has_role(role) || self.has_role("admin") {
            Ok(())
        } else {
            Err(StatusCode::FORBIDDEN)
        }
    }
}