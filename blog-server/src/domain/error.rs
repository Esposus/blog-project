use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("Пользователь не найден")]
    UserNotFound,
    #[error("Пользователь уже существует")]
    UserAlreadyExists,
    #[error("Неверные учетные данные")]
    InvalidCredentials,
    #[error("Поста не найден")]
    PostNotFound,
    #[error("Вы не можете выполнить это действие")]
    Forbidden,
    #[error("Ошибка базы данных: {0}")]
    DatabaseError(#[from] sqlx::Error),
    #[error("Ошибка JWT: {0}")]
    JwtError(#[from] jsonwebtoken::errors::Error),
    #[error("Ошибка хеширования: {0}")]
    HashingError(String),
}
