use std::sync::Arc;

use crate::infrastructure::repository::pg_user_repository::PgUserRepository;

mod domain;
mod application;
mod infrastructure;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok().expect("cannot load env");
    let database_url = std::env::var("DATABASE_URL").expect("cannot load DATABASE_URL");
    let db_pool = Arc::new(infrastructure::db::new_database(database_url.as_str()).await);
    let user_repo = Arc::new(PgUserRepository::new(db_pool.clone()));
}