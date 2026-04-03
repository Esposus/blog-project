use crate::application::{auth_service::AuthService, blog_service::BlogService};
use crate::domain::error::DomainError;
use crate::domain::post::{CreatePostRequest, UpdatePostRequest};
use crate::domain::user::{LoginRequest, RegisterRequest};
use crate::presentation::middleware::AuthenticatedUser;
use actix_web::{web, HttpMessage, HttpRequest, HttpResponse, Responder};
use std::sync::Arc;

pub async fn register(
    service: web::Data<Arc<AuthService>>,
    req: web::Json<RegisterRequest>,
) -> impl Responder {
    match service.register(req.into_inner()).await {
        Ok(resp) => HttpResponse::Created().json(resp),
        Err(DomainError::UserAlreadyExists) => HttpResponse::Conflict().body("User already exists"),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

pub async fn login(
    service: web::Data<Arc<AuthService>>,
    req: web::Json<LoginRequest>,
) -> impl Responder {
    match service.login(req.into_inner()).await {
        Ok(resp) => HttpResponse::Ok().json(resp),
        Err(DomainError::InvalidCredentials) => {
            HttpResponse::Unauthorized().body("Invalid credentials")
        }
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

pub async fn create_post(
    service: web::Data<Arc<BlogService>>,
    req: HttpRequest,
    post_req: web::Json<CreatePostRequest>,
) -> impl Responder {
    let extensions = req.extensions();
    let user = extensions.get::<AuthenticatedUser>().unwrap();
    match service
        .create_post(user.user_id, post_req.into_inner())
        .await
    {
        Ok(post) => HttpResponse::Created().json(post),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

pub async fn get_post(
    service: web::Data<Arc<BlogService>>,
    path: web::Path<i64>,
) -> impl Responder {
    let id = path.into_inner();
    match service.get_post(id).await {
        Ok(post) => HttpResponse::Ok().json(post),
        Err(DomainError::PostNotFound) => HttpResponse::NotFound().body("Post not found"),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

pub async fn update_post(
    service: web::Data<Arc<BlogService>>,
    req: HttpRequest,
    path: web::Path<i64>,
    update_req: web::Json<UpdatePostRequest>,
) -> impl Responder {
    let id = path.into_inner();
    let extensions = req.extensions();
    let user = extensions.get::<AuthenticatedUser>().unwrap();
    match service
        .update_post(id, user.user_id, update_req.into_inner())
        .await
    {
        Ok(post) => HttpResponse::Ok().json(post),
        Err(DomainError::PostNotFound) => HttpResponse::NotFound().body("Post not found"),
        Err(DomainError::Forbidden) => HttpResponse::Forbidden().body("Forbidden"),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

pub async fn delete_post(
    service: web::Data<Arc<BlogService>>,
    req: HttpRequest,
    path: web::Path<i64>,
) -> impl Responder {
    let id = path.into_inner();
    let extensions = req.extensions();
    let user = extensions.get::<AuthenticatedUser>().unwrap();
    match service.delete_post(id, user.user_id).await {
        Ok(()) => HttpResponse::NoContent().finish(),
        Err(DomainError::PostNotFound) => HttpResponse::NotFound().body("Post not found"),
        Err(DomainError::Forbidden) => HttpResponse::Forbidden().body("Forbidden"),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

pub async fn list_posts(
    service: web::Data<Arc<BlogService>>,
    query: web::Query<ListQuery>,
) -> impl Responder {
    let limit = query.limit.unwrap_or(10).min(100);
    let offset = query.offset.unwrap_or(0);
    match service.list_posts(limit, offset).await {
        Ok((posts, total)) => HttpResponse::Ok().json(serde_json::json!({
            "posts": posts,
            "total": total,
            "limit": limit,
            "offset": offset
        })),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

#[derive(serde::Deserialize)]
pub struct ListQuery {
    limit: Option<i32>,
    offset: Option<i32>,
}
