use axum::extract::{State};
use axum::http::StatusCode;
use axum::{Extension, Json};

use crate::application::error::AppError;
use crate::application::dto::user_dto::{Claims, CreateUserReq, TokenResponse, UpdateUserReq, UserLoginReq, UserResponse};
use crate::delivery::dto::ApiResponse;
use crate::infrastructure::server::AppDependencies;

pub async fn create(
    State(deps): State<AppDependencies>,
    Json(request): Json<CreateUserReq>
) -> Result<(StatusCode, Json<ApiResponse<UserResponse>>), AppError> {
    let response = deps.user_usecase.create(request).await?;

    Ok((StatusCode::OK, Json(ApiResponse::from(response))))
}

pub async fn update(
    State(deps): State<AppDependencies>,
    Extension(claims): Extension<Claims>,
    Json(mut request): Json<UpdateUserReq>
) -> Result<(StatusCode, Json<ApiResponse<UserResponse>>), AppError> {
    request.username = claims.sub;
    let response = deps.user_usecase.update(request).await?;

    Ok((StatusCode::OK, Json(ApiResponse::from(response))))
}

pub async fn login(
    State(deps): State<AppDependencies>,
    Json(request): Json<UserLoginReq>,
) -> Result<(StatusCode, Json<ApiResponse<TokenResponse>>), AppError> {
    let response = deps.user_usecase.login(request).await?;

    Ok((StatusCode::OK, Json(ApiResponse::from(response))))
}

pub async fn get_profile(
    State(deps): State<AppDependencies>,
    Extension(claims): Extension<Claims>
) -> Result<(StatusCode, Json<ApiResponse<UserResponse>>), AppError>{
    let username = claims.sub;

    let response = deps.user_usecase.find_by_username(username).await?;

    Ok((StatusCode::OK, Json(ApiResponse::from(response))))
}