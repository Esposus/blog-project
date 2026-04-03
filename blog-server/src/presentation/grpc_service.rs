use crate::application::{auth_service::AuthService, blog_service::BlogService as AppBlogService};
use crate::blog::blog_service_server::BlogService;
use crate::blog::{
    AuthResponse as ProtoAuthResponse, CreatePostRequest as ProtoCreatePostRequest,
    DeletePostRequest, Empty, GetPostRequest, ListPostsRequest, ListPostsResponse,
    LoginRequest as ProtoLoginRequest, PostResponse, RegisterRequest as ProtoRegisterRequest,
    UpdatePostRequest as ProtoUpdatePostRequest, User as ProtoUser,
};
use crate::domain::error::DomainError;
use crate::domain::post::{CreatePostRequest, UpdatePostRequest};
use crate::domain::user::{LoginRequest, RegisterRequest};
use std::sync::Arc;
use tonic::{Request, Response, Status};

pub struct GrpcBlogService {
    auth_service: Arc<AuthService>,
    blog_service: Arc<AppBlogService>,
}

impl GrpcBlogService {
    pub fn new(auth_service: Arc<AuthService>, blog_service: Arc<AppBlogService>) -> Self {
        Self {
            auth_service,
            blog_service,
        }
    }

    fn extract_user_id_from_metadata(
        &self,
        metadata: &tonic::metadata::MetadataMap,
    ) -> Result<i64, Status> {
        let auth = metadata
            .get("authorization")
            .ok_or_else(|| Status::unauthenticated("Missing token"))?;
        let auth_str = auth
            .to_str()
            .map_err(|_| Status::unauthenticated("Invalid token"))?;
        if !auth_str.starts_with("Bearer ") {
            return Err(Status::unauthenticated("Invalid auth format"));
        }
        let token = &auth_str[7..];
        let claims = self
            .auth_service
            .jwt_service()
            .verify_token(token)
            .map_err(|_| Status::unauthenticated("Invalid token"))?;
        Ok(claims.sub)
    }
}

#[tonic::async_trait]
impl BlogService for GrpcBlogService {
    async fn register(
        &self,
        request: Request<ProtoRegisterRequest>,
    ) -> Result<Response<ProtoAuthResponse>, Status> {
        let req = request.into_inner();
        let domain_req = RegisterRequest {
            username: req.username,
            email: req.email,
            password: req.password,
        };
        let resp = self
            .auth_service
            .register(domain_req)
            .await
            .map_err(|e| match e {
                DomainError::UserAlreadyExists => Status::already_exists("User already exists"),
                _ => Status::internal(e.to_string()),
            })?;
        Ok(Response::new(ProtoAuthResponse {
            token: resp.token,
            user: Some(ProtoUser {
                id: resp.user.id,
                username: resp.user.username,
                email: resp.user.email,
                created_at: resp.user.created_at.to_rfc3339(),
            }),
        }))
    }

    async fn login(
        &self,
        request: Request<ProtoLoginRequest>,
    ) -> Result<Response<ProtoAuthResponse>, Status> {
        let req = request.into_inner();
        let domain_req = LoginRequest {
            username: req.username,
            password: req.password,
        };
        let resp = self
            .auth_service
            .login(domain_req)
            .await
            .map_err(|e| match e {
                DomainError::InvalidCredentials => Status::unauthenticated("Invalid credentials"),
                _ => Status::internal(e.to_string()),
            })?;
        Ok(Response::new(ProtoAuthResponse {
            token: resp.token,
            user: Some(ProtoUser {
                id: resp.user.id,
                username: resp.user.username,
                email: resp.user.email,
                created_at: resp.user.created_at.to_rfc3339(),
            }),
        }))
    }

    async fn create_post(
        &self,
        request: Request<ProtoCreatePostRequest>,
    ) -> Result<Response<PostResponse>, Status> {
        let user_id = self.extract_user_id_from_metadata(request.metadata())?;
        let req = request.into_inner();
        let domain_req = CreatePostRequest {
            title: req.title,
            content: req.content,
        };
        let post = self
            .blog_service
            .create_post(user_id, domain_req)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;
        Ok(Response::new(post.into()))
    }

    async fn get_post(
        &self,
        request: Request<GetPostRequest>,
    ) -> Result<Response<PostResponse>, Status> {
        let req = request.into_inner();
        let post = self
            .blog_service
            .get_post(req.id)
            .await
            .map_err(|e| match e {
                DomainError::PostNotFound => Status::not_found("Post not found"),
                _ => Status::internal(e.to_string()),
            })?;
        Ok(Response::new(post.into()))
    }

    async fn update_post(
        &self,
        request: Request<ProtoUpdatePostRequest>,
    ) -> Result<Response<PostResponse>, Status> {
        let user_id = self.extract_user_id_from_metadata(request.metadata())?;
        let req = request.into_inner();
        let domain_req = UpdatePostRequest {
            title: req.title,
            content: req.content,
        };
        let post = self
            .blog_service
            .update_post(req.id, user_id, domain_req)
            .await
            .map_err(|e| match e {
                DomainError::PostNotFound => Status::not_found("Post not found"),
                DomainError::Forbidden => Status::permission_denied("Forbidden"),
                _ => Status::internal(e.to_string()),
            })?;
        Ok(Response::new(post.into()))
    }

    async fn delete_post(
        &self,
        request: Request<DeletePostRequest>,
    ) -> Result<Response<Empty>, Status> {
        let user_id = self.extract_user_id_from_metadata(request.metadata())?;
        let req = request.into_inner();
        self.blog_service
            .delete_post(req.id, user_id)
            .await
            .map_err(|e| match e {
                DomainError::PostNotFound => Status::not_found("Post not found"),
                DomainError::Forbidden => Status::permission_denied("Forbidden"),
                _ => Status::internal(e.to_string()),
            })?;
        Ok(Response::new(Empty {}))
    }

    async fn list_posts(
        &self,
        request: Request<ListPostsRequest>,
    ) -> Result<Response<ListPostsResponse>, Status> {
        let req = request.into_inner();
        let limit = req.limit;
        let offset = req.offset;
        let (posts, total) = self
            .blog_service
            .list_posts(limit, offset)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;
        let proto_posts = posts.into_iter().map(|p| p.into()).collect();
        Ok(Response::new(ListPostsResponse {
            posts: proto_posts,
            total,
            limit,
            offset,
        }))
    }
}

impl From<crate::domain::post::Post> for PostResponse {
    fn from(p: crate::domain::post::Post) -> Self {
        PostResponse {
            id: p.id,
            title: p.title,
            content: p.content,
            author_id: p.author_id,
            created_at: p.created_at.to_rfc3339(),
            updated_at: p.updated_at.to_rfc3339(),
        }
    }
}
