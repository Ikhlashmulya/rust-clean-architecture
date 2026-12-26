use std::sync::Arc;

use validator::Validate;

use crate::{application::{dto::user_dto::{CreateUserReq, TokenResponse, UpdateUserReq, UserLoginReq, UserResponse}, error::AppError, repository::user_repository::UserRepository}, domain::user_entity::User, infrastructure::security::{generate_token, hash_password, verify_password}};

pub struct UserUsecase {
    user_repo: Arc<dyn UserRepository>
}

impl UserUsecase {
    pub fn new(user_repo: Arc<dyn UserRepository>) -> Self {
        Self { user_repo }
    }

    pub async fn create(&self, req: CreateUserReq) -> Result<UserResponse, AppError> {
        match req.validate() {
            Ok(_) => (),
            Err(err) => return Err(AppError::BadRequest(err.to_string())),
        }
        
        let user = self.user_repo.find_by_username(req.username.clone()).await?;

        if user.is_some() {
            return Err(AppError::BadRequest("user already exist".to_string()));
        }

        drop(user);

        let hashed_password = hash_password(req.password)?;

        let user = User {
            username: req.username,
            name: req.name,
            password: hashed_password
        };

        let result = self.user_repo.create(user).await?;

        Ok(UserResponse { username: result.username, name: result.name })
    }

    pub async fn update(&self, req: UpdateUserReq) -> Result<UserResponse, AppError> {
        match req.validate() {
            Ok(_) => (),
            Err(err) => return Err(AppError::BadRequest(err.to_string())),
        }
        
        let mut user = self.user_repo
            .find_by_username(req.username.clone())
            .await?
            .ok_or_else(|| AppError::NotFound("user not found".to_string()))?;

        if let Some(name) = req.name {
            user.name = name;
        }

        if let Some(password) = req.password {
            let hashed_password = hash_password(password)?;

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

    pub async fn login(&self, req: UserLoginReq) -> Result<TokenResponse, AppError> {
        match req.validate() {
            Ok(_) => (),
            Err(err) => return Err(AppError::BadRequest(err.to_string())),
        }
        
        let user = self.user_repo
            .find_by_username(req.username)
            .await?
            .ok_or_else(|| AppError::NotFound("user not found".to_string()))?;

        let is_password_valid = verify_password(req.password, user.password)?;

        if !is_password_valid {
            return Err(AppError::BadRequest("Password not valid".to_string()));
        }

        let token = generate_token(user.username.as_str(), "secret")?;

        Ok(TokenResponse { token })
    }

    pub async fn find_by_username(&self, username: String) -> Result<UserResponse, AppError> {
        let user = self.user_repo
            .find_by_username(username)
            .await?
            .ok_or_else(|| AppError::NotFound("user not found".to_string()))?;

        Ok(UserResponse { name: user.name, username: user.username })
    }
}
