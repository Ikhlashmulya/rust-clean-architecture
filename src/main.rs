mod domain;
mod application;
mod infrastructure;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok().expect("cannot load env");
    let database_url = std::env::var("DATABASE_URL").expect("cannot load DATABASE_URL");
    let db_pool = infrastructure::db::new_database(database_url.as_str());
}