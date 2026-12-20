use async_trait::async_trait;

use crate::{application::error::AppError, domain::user_entity::User};

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create(&self, user: User) -> Result<User, AppError>;
    async fn update(&self, user: User) -> Result<User, AppError>;
    async fn delete(&self, username: String) -> Result<bool, AppError>;
    async fn find_by_username(&self, username: String) -> Result<Option<User>, AppError>;
}