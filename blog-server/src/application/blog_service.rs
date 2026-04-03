use crate::data::post_repository::{PostRepository, PostgresPostRepository};
use crate::domain::error::DomainError;
use crate::domain::post::{CreatePostRequest, Post, UpdatePostRequest};
use std::sync::Arc;

pub struct BlogService {
    post_repo: Arc<PostgresPostRepository>,
}

impl BlogService {
    pub fn new(post_repo: Arc<PostgresPostRepository>) -> Self {
        Self { post_repo }
    }

    pub async fn create_post(
        &self,
        author_id: i64,
        req: CreatePostRequest,
    ) -> Result<Post, DomainError> {
        self.post_repo
            .create(author_id, &req.title, &req.content)
            .await
    }

    pub async fn get_post(&self, id: i64) -> Result<Post, DomainError> {
        self.post_repo
            .find_by_id(id)
            .await?
            .ok_or(DomainError::PostNotFound)
    }

    pub async fn update_post(
        &self,
        id: i64,
        author_id: i64,
        req: UpdatePostRequest,
    ) -> Result<Post, DomainError> {
        let post = self.get_post(id).await?;
        if post.author_id != author_id {
            return Err(DomainError::Forbidden);
        }
        self.post_repo
            .update(id, &req.title, &req.content)
            .await?
            .ok_or(DomainError::PostNotFound)
    }

    pub async fn delete_post(&self, id: i64, author_id: i64) -> Result<(), DomainError> {
        let post = self.get_post(id).await?;
        if post.author_id != author_id {
            return Err(DomainError::Forbidden);
        }
        self.post_repo.delete(id).await?;
        Ok(())
    }

    pub async fn list_posts(
        &self,
        limit: i32,
        offset: i32,
    ) -> Result<(Vec<Post>, i64), DomainError> {
        self.post_repo.list(limit, offset).await
    }
}
