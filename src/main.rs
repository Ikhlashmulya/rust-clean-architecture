use crate::infrastructure::messaging::rabbitmq_user_publisher::RabbitMqUserPublisher;
use std::sync::Arc;

use crate::{application::usecase::user_usecase::UserUsecase, infrastructure::{repository::pg_user_repository::PgUserRepository, server::{AppDependencies, Server}}};

mod domain;
mod application;
mod infrastructure;
mod delivery;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok().expect("cannot load env");
    infrastructure::logger::init_logger();
    
    let database_url = std::env::var("DATABASE_URL").expect("cannot load DATABASE_URL");
    let db_pool = Arc::new(infrastructure::db::new_database(database_url.as_str()).await);
    let user_repo = Arc::new(PgUserRepository::new(db_pool.clone()));
    let rabbitmq_url = std::env::var("RABBITMQ_URL").expect("cannot load RABBITMQ_URL");
    let user_publisher = Arc::new(RabbitMqUserPublisher::new(&rabbitmq_url)
        .await.expect("cannot connect to RabbitMQ"));
    let user_usecase = Arc::new(UserUsecase::new(user_repo, user_publisher));
    
    let port = std::env::var("APP_PORT").expect("cannot load env APP_PORT");
    
    tracing::info!("server running on 0.0.0.0:{}", port);
    let server = Server::new(AppDependencies { user_usecase });
    server.run(port).await;
}
