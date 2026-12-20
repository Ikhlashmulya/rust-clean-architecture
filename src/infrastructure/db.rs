use sqlx::{PgPool, postgres::PgPoolOptions};

pub async fn new_database(url: &str) -> PgPool {
    PgPoolOptions::new()
        .max_connections(10)
        .connect(url)
        .await
        .expect("failed to connect database")
}