use crate::data::user_repository::{PostgresUserRepository, UserRepository};
use crate::domain::error::DomainError;
use crate::domain::user::{AuthResponse, LoginRequest, RegisterRequest};
use crate::infrastructure::jwt::JwtService;
use argon2::password_hash::{rand_core::OsRng, SaltString};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use std::sync::Arc;
use tracing::info;

pub struct AuthService {
    user_repo: Arc<PostgresUserRepository>,
    jwt_service: Arc<JwtService>,
}

impl AuthService {
    pub fn new(user_repo: Arc<PostgresUserRepository>, jwt_service: Arc<JwtService>) -> Self {
        Self {
            user_repo,
            jwt_service,
        }
    }

    pub fn jwt_service(&self) -> &JwtService {
        &self.jwt_service
    }

    pub async fn register(&self, req: RegisterRequest) -> Result<AuthResponse, DomainError> {
        if self
            .user_repo
            .find_by_username(&req.username)
            .await?
            .is_some()
        {
            return Err(DomainError::UserAlreadyExists);
        }
        if self.user_repo.find_by_email(&req.email).await?.is_some() {
            return Err(DomainError::UserAlreadyExists);
        }

        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let password_hash = argon2
            .hash_password(req.password.as_bytes(), &salt)
            .map_err(|e| DomainError::HashingError(e.to_string()))?
            .to_string();

        let user = self
            .user_repo
            .create(&req.username, &req.email, &password_hash)
            .await?;
        let token = self.jwt_service.generate_token(user.id, &user.username)?;
        info!("User registered: {}", user.username);
        Ok(AuthResponse {
            token,
            user: user.into(),
        })
    }

    pub async fn login(&self, req: LoginRequest) -> Result<AuthResponse, DomainError> {
        let user = self
            .user_repo
            .find_by_username(&req.username)
            .await?
            .ok_or(DomainError::InvalidCredentials)?;

        let parsed_hash =
            PasswordHash::new(&user.password_hash).map_err(|_| DomainError::InvalidCredentials)?;
        let argon2 = Argon2::default();
        argon2
            .verify_password(req.password.as_bytes(), &parsed_hash)
            .map_err(|_| DomainError::InvalidCredentials)?;

        let token = self.jwt_service.generate_token(user.id, &user.username)?;
        info!("User logged in: {}", user.username);
        Ok(AuthResponse {
            token,
            user: user.into(),
        })
    }
}
