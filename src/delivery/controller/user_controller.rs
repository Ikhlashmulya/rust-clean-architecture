use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Json};
use serde_json::{Value, json};

use crate::application::error::AppError;
use crate::application::usecase::user_usecase::{CreateUserReq, UpdateUserReq};
use crate::infrastructure::app::AppDependencies;

pub async fn create_user(
    State(deps): State<AppDependencies>,
    Json(request): Json<CreateUserReq>
) -> Result<(StatusCode, Json<Value>), AppError> {
    let response = deps.user_usecase.create(request).await?;

    Ok((StatusCode::OK, Json(json!({ "data": response }))))
}

pub async fn update_user(
    State(deps): State<AppDependencies>,
    Json(request): Json<UpdateUserReq>
) -> Result<(StatusCode, Json<Value>), AppError> {
    let response = deps.user_usecase.update(request).await?;

    Ok((StatusCode::OK, Json(json!({ "data": response }))))
}

pub async fn delete_user(
    State(deps): State<AppDependencies>,
    Path(username): Path<String>
) -> Result<(StatusCode, Json<Value>), AppError> {
    let response = deps.user_usecase.delete(username).await?;

    Ok((StatusCode::OK, Json(json!({ "data": response }))))
}

pub async fn find_user_by_username(
    State(deps): State<AppDependencies>,
    Path(username): Path<String>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let response = deps.user_usecase.find_by_username(username).await?;

    Ok((StatusCode::OK, Json(json!({ "data": response }))))
}