use thiserror::Error;

#[derive(Debug, Error)]
pub enum BlogClientError {
    #[error("Ошибка HTTP: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Ошибка gRPC: {0}")]
    Grpc(tonic::Status),
    #[error("Ошибка транспорта: {0}")]
    Transport(String),
    #[error("Не найдено")]
    NotFound,
    #[error("Не авторизован")]
    Unauthorized,
    #[error("Неверный запрос: {0}")]
    InvalidRequest(String),
}

impl From<tonic::Status> for BlogClientError {
    fn from(status: tonic::Status) -> Self {
        match status.code() {
            tonic::Code::NotFound => BlogClientError::NotFound,
            tonic::Code::Unauthenticated => BlogClientError::Unauthorized,
            _ => BlogClientError::Grpc(status),
        }
    }
}
