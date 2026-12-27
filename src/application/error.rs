pub enum AppError {
    Database(sqlx::Error),
    Internal,
    NotFound(String),
    BadRequest(String),
    Unauthorized(String)
}
