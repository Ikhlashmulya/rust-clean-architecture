use std::sync::Arc;

use axum::Router;
use tokio::net::TcpListener;

use crate::{application::usecase::user_usecase::UserUsecase, delivery::routes};

#[derive(Clone)]
pub struct AppDependencies {
    pub user_usecase: Arc<UserUsecase>
}

pub struct Server {
    deps: AppDependencies
}

impl Server {
    pub fn new(deps: AppDependencies) -> Self {
        Self { deps }
    }

    pub async fn run(&self, port: String) {
        let app = Router::new()
            .merge(routes::create_public_routes())
            .merge(routes::create_private_routes())
            .with_state(AppDependencies { user_usecase: self.deps.user_usecase.clone() });
        
        let listener = TcpListener::bind(format!("0.0.0.0:{}",port)).await.unwrap();
        axum::serve(listener, app).await.unwrap();
    }
}