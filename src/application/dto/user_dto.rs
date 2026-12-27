use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::domain::user_entity::User;


#[derive(Deserialize, Validate)]
pub struct CreateUserReq {
    #[validate(length(min=1, max=100))]
    pub username: String,
    #[validate(length(min=8, max=100))]
    pub password: String,
    #[validate(length(min=1, max=100))]
    pub name: String
}

#[derive(Deserialize, Validate)]
pub struct UpdateUserReq {
    #[serde(skip_deserializing)]
    #[validate(length(min=1, max=100))]
    pub username: String,
    #[validate(length(min=8, max=100))]
    pub password: Option<String>,
    #[validate(length(min=1, max=100))]
    pub name: Option<String>
}

#[derive(Serialize)]
pub struct UserResponse {
    pub username: String,
    pub name: String
}

impl From<User> for UserResponse {
    fn from(value: User) -> Self {
        UserResponse { username: value.username, name: value.name }
    }
}

#[derive(Deserialize, Validate)]
pub struct UserLoginReq {
    #[validate(length(min=1, max=100))]
    pub username: String,
    #[validate(length(min=8, max=100))]
    pub password: String
}

#[derive(Serialize)]
pub struct TokenResponse {
    pub token: String
}

impl From<String> for TokenResponse {
    fn from(value: String) -> Self {
        TokenResponse { token: value }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
   pub sub: String,
   pub exp: usize
}