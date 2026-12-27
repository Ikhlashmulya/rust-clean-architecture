pub enum AppError {
    Database(sqlx::Error),
    Internal(String),
    NotFound(String),
    BadRequest(String),
    Unauthorized(String)
}
