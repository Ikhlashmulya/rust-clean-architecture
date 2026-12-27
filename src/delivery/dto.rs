use serde::Serialize;

#[derive(Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub data: T
}

impl<T> From<T> for ApiResponse<T> where T: Serialize {
    fn from(value: T) -> Self {
        ApiResponse { data: value }
    }
}

#[derive(Serialize)]
pub struct ErrorResponse<T> {
    pub error: T
}