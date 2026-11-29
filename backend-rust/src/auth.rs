use argon2::{password_hash::{rand_core::OsRng, PasswordHasher, PasswordVerifier, SaltString}, Argon2};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub roles: Vec<String>,
    pub exp: usize,
    pub token_type: String,
}

pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2.hash_password(password.as_bytes(), &salt)?;
    Ok(hash.to_string())
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    let parsed = match argon2::password_hash::PasswordHash::new(hash) {
        Ok(h) => h,
        Err(_) => return false,
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

pub fn create_access_token(user_id: &str, roles: &[String]) -> Result<String, jsonwebtoken::errors::Error> {
    let secret = env::var("SECRET_KEY").unwrap_or_else(|_| {
        eprintln!("FATAL: SECRET_KEY environment variable must be set. Generate one with: openssl rand -hex 32");
        std::process::exit(1);
    });
    let exp = chrono::Utc::now().timestamp() as usize + 30 * 60;
    let claims = Claims {
        sub: user_id.to_string(),
        roles: roles.to_vec(),
        exp,
        token_type: "access".to_string(),
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_bytes()))
}

pub fn create_refresh_token(user_id: &str) -> Result<String, jsonwebtoken::errors::Error> {
    let secret = env::var("SECRET_KEY").unwrap_or_else(|_| { eprintln!("FATAL: SECRET_KEY must be set"); std::process::exit(1); });
    let exp = chrono::Utc::now().timestamp() as usize + 7 * 24 * 3600;
    let claims = Claims {
        sub: user_id.to_string(),
        roles: vec![],
        exp,
        token_type: "refresh".to_string(),
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_bytes()))
}

pub fn decode_token(token: &str) -> Option<Claims> {
    let secret = env::var("SECRET_KEY").unwrap_or_else(|_| { eprintln!("FATAL: SECRET_KEY must be set"); std::process::exit(1); });
    let validation = Validation::default();
    match decode::<Claims>(token, &DecodingKey::from_secret(secret.as_bytes()), &validation) {
        Ok(td) => Some(td.claims),
        Err(e) => {
            tracing::error!("Token decode failed: {:?}", e);
            None
        }
    }
}