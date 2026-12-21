use std::sync::Arc;

use crate::application::usecase::user_usecase::UserUsecase;

#[derive(Clone)]
pub struct AppDependencies {
    pub user_usecase: Arc<UserUsecase>
}

