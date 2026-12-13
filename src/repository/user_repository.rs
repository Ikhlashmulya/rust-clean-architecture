use async_trait::async_trait;

use crate::model::user_model::User;

#[async_trait]
pub trait UserRepository {
    async fn create(user: User) -> Result<User, sqlx::Error>;
    async fn update(user: User) -> Result<User, sqlx::Error>;
    async fn delete(username: String) -> Result<(), sqlx::Error>;
    async fn find_by_username(username: String) -> Result<User, sqlx::Error>;
}