use serde::{Deserialize, Serialize};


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

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
   pub sub: String,
   pub exp: usize
}