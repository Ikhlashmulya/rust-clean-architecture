use std::{sync::LazyLock, time::{SystemTime, UNIX_EPOCH}};

use bcrypt::DEFAULT_COST;
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode, errors::ErrorKind};

use crate::application::{dto::user_dto::Claims, error::AppError};

static JWT_SECRET: LazyLock<String> = LazyLock::new(|| {
    std::env::var("JWT_SECRET").expect("cannot load JWT_SECRET")
});

pub fn hash_password(password: String) -> Result<String, AppError> {
    match bcrypt::hash(password, DEFAULT_COST) {
        Ok(hashed) => Ok(hashed),
        Err(err) => Err(AppError::Internal(err.to_string())),
    }
}

pub fn verify_password(password: String, hash: String) -> Result<bool, AppError> {
    match bcrypt::verify(password, hash.as_str()) {
        Ok(is_valid) => Ok(is_valid),
        Err(err) => Err(AppError::Internal(err.to_string())),
    }
}

const ONE_DAY: usize = 60 * 60 * 24;

pub fn generate_token(sub: &str) -> Result<String, AppError> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|err| AppError::Internal(err.to_string()))?
        .as_secs() as usize;

    let claims = Claims {
        sub: sub.to_string(),
        exp: now + ONE_DAY,
    };
    
    let token = encode(
        &Header::default(), 
        &claims, 
        &EncodingKey::from_secret(JWT_SECRET.as_bytes()).unwrap()
    ).unwrap();

    Ok(token)
}

pub fn verify_token(token: &str) -> Result<Claims, AppError> {
    let token_data = decode::<Claims>(
        token, 
        &DecodingKey::from_secret(JWT_SECRET.as_bytes()).unwrap(),
        &Validation::default()
    ).map_err(|err| match err.kind() {
        ErrorKind::ExpiredSignature => AppError::Unauthorized("token already expired".to_string()),
        _ => AppError::Unauthorized("token is not valid".to_string())
    })?;

    Ok(token_data.claims)
}