use std::sync::Arc;

use axum::{Router, routing::post};
use tokio::net::TcpListener;

use crate::{application::usecase::user_usecase::UserUsecase, delivery::controller::user_controller::{create_user, login}, infrastructure::{app::AppDependencies, repository::pg_user_repository::PgUserRepository}};

mod domain;
mod application;
mod infrastructure;
mod delivery;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok().expect("cannot load env");
    let database_url = std::env::var("DATABASE_URL").expect("cannot load DATABASE_URL");
    let db_pool = Arc::new(infrastructure::db::new_database(database_url.as_str()).await);
    let user_repo = Arc::new(PgUserRepository::new(db_pool.clone()));
    let user_usecase = Arc::new(UserUsecase::new(user_repo));
    
    let app = Router::new()
        .route("/users", post(create_user))
        .route("/users/login", post(login))
        .with_state(AppDependencies { user_usecase });
    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
