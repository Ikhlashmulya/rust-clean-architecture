use std::sync::Arc;

use async_trait::async_trait;
use sqlx::PgPool;

use crate::{application::{error::AppError, repository::user_repository::UserRepository}, domain::user_entity::User};

pub struct PgUserRepository {
    pg_pool: Arc<PgPool>
}

impl PgUserRepository {
    pub fn new(pg_pool: Arc<PgPool>) -> Self {
        Self { pg_pool }
    }
}

#[async_trait]
impl UserRepository for PgUserRepository {
    
    async fn create(&self, user: User) -> Result<User, AppError> {
        let result = match sqlx::query_as!(
            User,
            "INSERT INTO users (username, password, name) VALUES ($1, $2, $3) RETURNING username, password, name", 
            user.username, user.password, user.name
        ).fetch_one(self.pg_pool.as_ref()).await {
            Ok(user) => user,
            Err(err) => return Err(AppError::Database(err))
        };

        Ok(result)
    }

    async fn update(&self, user: User) -> Result<User, AppError> {
        let result = match sqlx::query_as!(
            User,
            "UPDATE users SET password = $1, name = $2 WHERE username = $3 RETURNING username, password, name", 
            user.password, user.name, user.username
        ).fetch_one(self.pg_pool.as_ref()).await {
            Ok(user) => user,
            Err(err) => return Err(AppError::Database(err))
        };

        Ok(result)
    }

    async fn delete(&self, username: String) -> Result<bool, AppError> {
        match sqlx::query!(
            "DELETE FROM users WHERE username = $1", 
            username
        ).execute(self.pg_pool.as_ref()).await {
            Ok(_) => Ok(true),
            Err(err) => return Err(AppError::Database(err))
        }
    }

    async fn find_by_username(&self, username: String) -> Result<Option<User> , AppError> {
        match sqlx::query_as!(
            User,
            "SELECT username, name, password FROM users WHERE username = $1", 
            username
        ).fetch_optional(self.pg_pool.as_ref()).await {
            Ok(user) => Ok(user),
            Err(err) => return Err(AppError::Database(err))
        }
    }
}
