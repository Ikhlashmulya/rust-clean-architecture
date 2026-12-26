use axum::{Router, middleware, routing::{get, patch, post}};

use crate::{delivery::{self, controller::user_controller}, infrastructure::server::AppDependencies};

pub fn create_public_routes() -> Router<AppDependencies> {
    Router::new()
        .route("/users", post(user_controller::create))
        .route("/users/login", post(user_controller::login))
}

pub fn create_private_routes() -> Router<AppDependencies> {
    Router::new()
        .route("/users", patch(user_controller::update))
        .route("/users", get(user_controller::get_profile))
        .layer(middleware::from_fn(delivery::middleware::auth_middleware::auth))
}