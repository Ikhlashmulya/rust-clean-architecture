use std::sync::Arc;

use bcrypt::DEFAULT_COST;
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

    pub async fn delete(&self, username: String) -> Result<bool, AppError> {
        let user = self.user_repo.find_by_username(username.clone()).await?;

        if user.is_none() {
            return Err(AppError::NotFound("user not found".to_string()));
        }

        let result = self.user_repo.delete(user.unwrap().username).await?;

        Ok(result)
    }

    pub async fn find_by_username(&self, username: String) -> Result<Option<UserResponse>, AppError> {
        match self.user_repo.find_by_username(username).await? {
            Some(user) => Ok(Some(UserResponse { name: user.name, username: user.username })),
            None => Ok(None)
        }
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