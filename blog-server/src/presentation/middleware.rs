use crate::infrastructure::jwt::JwtService;
use actix_web::{dev::ServiceRequest, Error, HttpMessage};
use actix_web_httpauth::extractors::bearer::BearerAuth;
use std::sync::Arc;

pub struct AuthenticatedUser {
    pub user_id: i64,
    pub username: String,
}

pub async fn jwt_validator(
    req: ServiceRequest,
    credentials: BearerAuth,
    jwt_service: Arc<JwtService>,
) -> Result<ServiceRequest, (Error, ServiceRequest)> {
    match jwt_service.verify_token(credentials.token()) {
        Ok(claims) => {
            req.extensions_mut().insert(AuthenticatedUser {
                user_id: claims.sub,
                username: claims.username,
            });
            Ok(req)
        }
        Err(_) => {
            let (req, payload) = req.into_parts();
            let err = actix_web::error::ErrorUnauthorized("Invalid token");
            Err((err, ServiceRequest::from_parts(req, payload)))
        }
    }
}
