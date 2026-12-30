use crate::application::messaging::user_publisher::{UserCreatedEvent, UserPublisher};
use std::sync::Arc;

use validator::Validate;

use crate::{
    application::{
        dto::user_dto::{CreateUserReq, TokenResponse, UpdateUserReq, UserLoginReq, UserResponse},
        error::AppError,
        repository::user_repository::UserRepository,
    },
    domain::user_entity::User,
    infrastructure::security::{generate_token, hash_password, verify_password},
};

pub struct UserUsecase {
    user_repo: Arc<dyn UserRepository>,
    user_publisher: Arc<dyn UserPublisher>,
}

impl UserUsecase {
    pub fn new(user_repo: Arc<dyn UserRepository>, user_publisher: Arc<dyn UserPublisher>) -> Self {
        Self {
            user_repo,
            user_publisher,
        }
    }

    pub async fn create(&self, req: CreateUserReq) -> Result<UserResponse, AppError> {
        match req.validate() {
            Ok(_) => (),
            Err(err) => return Err(AppError::BadRequest(err.to_string())),
        }

        let user = self
            .user_repo
            .find_by_username(req.username.clone())
            .await?;

        if user.is_some() {
            return Err(AppError::BadRequest("user already exist".to_string()));
        }

        drop(user);

        let hashed_password = hash_password(req.password)?;

        let user = User {
            username: req.username,
            name: req.name,
            password: hashed_password,
        };

        let result = self.user_repo.create(user).await?;
        self.user_publisher
            .publish_created(UserCreatedEvent {
                username: result.username.clone(),
                name: result.name.clone(),
            })
            .await?;

        Ok(UserResponse::from(result))
    }

    pub async fn update(&self, req: UpdateUserReq) -> Result<UserResponse, AppError> {
        match req.validate() {
            Ok(_) => (),
            Err(err) => return Err(AppError::BadRequest(err.to_string())),
        }

        let mut user = self
            .user_repo
            .find_by_username(req.username.clone())
            .await?
            .ok_or_else(|| AppError::NotFound("user not found".to_string()))?;

        if let Some(name) = req.name {
            user.name = name;
        }

        if let Some(password) = req.password {
            let hashed_password = hash_password(password)?;

            user.password = hashed_password;
        }

        let user = User {
            username: req.username,
            name: user.name,
            password: user.password,
        };

        let result = self.user_repo.update(user).await?;

        Ok(UserResponse::from(result))
    }

    pub async fn login(&self, req: UserLoginReq) -> Result<TokenResponse, AppError> {
        match req.validate() {
            Ok(_) => (),
            Err(err) => return Err(AppError::BadRequest(err.to_string())),
        }

        let user = self
            .user_repo
            .find_by_username(req.username)
            .await?
            .ok_or_else(|| AppError::NotFound("user not found".to_string()))?;

        let is_password_valid = verify_password(req.password, user.password)?;

        if !is_password_valid {
            return Err(AppError::BadRequest("Password not valid".to_string()));
        }

        let token = generate_token(user.username.as_str())?;

        Ok(TokenResponse::from(token))
    }

    pub async fn find_by_username(&self, username: String) -> Result<UserResponse, AppError> {
        let user = self
            .user_repo
            .find_by_username(username)
            .await?
            .ok_or_else(|| AppError::NotFound("user not found".to_string()))?;

        Ok(UserResponse::from(user))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use std::sync::Mutex;

    struct Repository {
        exists: bool,
        fail: bool,
        saved: Mutex<bool>,
    }

    #[async_trait]
    impl UserRepository for Repository {
        async fn create(&self, user: User) -> Result<User, AppError> {
            if self.fail {
                return Err(AppError::Internal("database unavailable".into()));
            }
            *self.saved.lock().unwrap() = true;
            Ok(user)
        }
        async fn update(&self, _: User) -> Result<User, AppError> {
            unreachable!()
        }
        async fn find_by_username(&self, username: String) -> Result<Option<User>, AppError> {
            Ok(self.exists.then(|| User {
                username,
                name: "Alice".into(),
                password: "hash".into(),
            }))
        }
    }

    struct Publisher {
        repo: Arc<Repository>,
        events: Mutex<Vec<UserCreatedEvent>>,
        fail: bool,
    }

    #[async_trait]
    impl UserPublisher for Publisher {
        async fn publish_created(&self, event: UserCreatedEvent) -> Result<(), AppError> {
            assert!(
                *self.repo.saved.lock().unwrap(),
                "publish must follow database insert"
            );
            if self.fail {
                return Err(AppError::Internal("broker unavailable".into()));
            }
            self.events.lock().unwrap().push(event);
            Ok(())
        }
    }

    async fn create(
        exists: bool,
        database_failure: bool,
        broker_failure: bool,
    ) -> (Result<UserResponse, AppError>, Arc<Publisher>) {
        let repo = Arc::new(Repository {
            exists,
            fail: database_failure,
            saved: Mutex::new(false),
        });
        let publisher = Arc::new(Publisher {
            repo: repo.clone(),
            events: Mutex::new(vec![]),
            fail: broker_failure,
        });
        let result = UserUsecase::new(repo, publisher.clone())
            .create(CreateUserReq {
                username: "alice".into(),
                name: "Alice".into(),
                password: "password123".into(),
            })
            .await;
        (result, publisher)
    }

    #[tokio::test]
    async fn publishes_created_user_without_password() {
        let (result, publisher) = create(false, false, false).await;
        assert!(result.is_ok());
        let events = publisher.events.lock().unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(
            serde_json::to_value(&events[0]).unwrap(),
            serde_json::json!({"username": "alice", "name": "Alice"})
        );
    }

    #[tokio::test]
    async fn duplicate_user_does_not_publish() {
        let (result, publisher) = create(true, false, false).await;
        assert!(matches!(result, Err(AppError::BadRequest(_))));
        assert!(publisher.events.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn database_failure_does_not_publish() {
        let (result, publisher) = create(false, true, false).await;
        assert!(result.is_err());
        assert!(publisher.events.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn publish_failure_is_propagated_after_insert() {
        let (result, publisher) = create(false, false, true).await;
        assert!(matches!(result, Err(AppError::Internal(_))));
        assert!(*publisher.repo.saved.lock().unwrap());
    }
}
