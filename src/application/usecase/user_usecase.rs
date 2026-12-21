use std::sync::Arc;

use bcrypt::DEFAULT_COST;
use jsonwebtoken::{EncodingKey, Header, encode};
use serde::{Deserialize, Serialize};

use crate::{application::{error::AppError, repository::user_repository::UserRepository}, domain::user_entity::User};

pub struct UserUsecase {
    user_repo: Arc<dyn UserRepository>
}

impl UserUsecase {
    pub fn new(user_repo: Arc<dyn UserRepository>) -> Self {
        Self { user_repo }
    }

    pub async fn create(&self, req: CreateUserReq) -> Result<UserResponse, AppError> {
        let user = self.user_repo.find_by_username(req.username.clone()).await?;

        if user.is_some() {
            return Err(AppError::BadRequest("user already exist".to_string()));
        }

        drop(user);

        let hashed_password = match bcrypt::hash(req.password.as_str(), DEFAULT_COST) {
            Ok(value) => value,
            Err(err) => { return Err(AppError::Internal(err.to_string())) }
        };

        let user = User {
            username: req.username,
            name: req.name,
            password: hashed_password
        };

        let result = self.user_repo.create(user).await?;

        Ok(UserResponse { username: result.username, name: result.name })
    }

    pub async fn update(&self, req: UpdateUserReq) -> Result<UserResponse, AppError> {
        let mut user = self.user_repo
            .find_by_username(req.username.clone())
            .await?
            .ok_or_else(|| AppError::NotFound("user not found".to_string()))?;

        if let Some(name) = req.name {
            user.name = name;
        }

        if let Some(password) = req.password {
            let hashed_password = match bcrypt::hash(password.as_str(), DEFAULT_COST) {
                Ok(value) => value,
                Err(err) => { return Err(AppError::Internal(err.to_string())) }
            };

            user.password = hashed_password;
        }

        let user = User {
            username: req.username,
            name: user.name,
            password: user.password
        };

        let result = self.user_repo.update(user).await?;

        Ok(UserResponse { username: result.username, name: result.name })
    }

    pub async fn find_by_username(&self, username: String) -> Result<Option<UserResponse>, AppError> {
        match self.user_repo.find_by_username(username).await? {
            Some(user) => Ok(Some(UserResponse { name: user.name, username: user.username })),
            None => Ok(None)
        }
    }

    pub async fn login(&self, req: UserLoginReq) -> Result<TokenResponse, AppError> {
        let user = self.user_repo
            .find_by_username(req.username)
            .await?
            .ok_or_else(|| AppError::NotFound("user not found".to_string()))?;

        let is_password_valid = match bcrypt::verify(req.password, user.password.as_str()) {
            Ok(is_valid) => is_valid,
            Err(err) => return Err(AppError::Internal(err.to_string()))
        };

        if !is_password_valid {
            return Err(AppError::BadRequest("Password not valid".to_string()));
        }

        let my_claims = Claims {
            sub: user.username
        };

        let token = encode(&Header::default(), &my_claims, &EncodingKey::from_secret("secret".as_ref()).unwrap()).unwrap();

        Ok(TokenResponse { token })
    }
}

#[derive(Deserialize)]
pub struct CreateUserReq {
    pub username: String,
    pub password: String,
    pub name: String
}

#[derive(Deserialize)]
pub struct UpdateUserReq {
    #[serde(skip_deserializing)]
    pub username: String,
    pub password: Option<String>,
    pub name: Option<String>
}


#[derive(Serialize)]
pub struct UserResponse {
    pub username: String,
    pub name: String
}

#[derive(Deserialize)]
pub struct UserLoginReq {
    pub username: String,
    pub password: String
}

#[derive(Serialize)]
pub struct TokenResponse {
    pub token: String
}

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
   sub: String,
}