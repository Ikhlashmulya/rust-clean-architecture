use async_trait::async_trait;
use serde::Serialize;

use crate::application::error::AppError;

pub const USER_CREATED_TOPIC: &str = "user.created";

#[derive(Debug, Serialize)]
pub struct UserCreatedEvent {
    pub username: String,
    pub name: String,
}

#[async_trait]
pub trait UserPublisher: Send + Sync {
    async fn publish_created(&self, event: UserCreatedEvent) -> Result<(), AppError>;
}
