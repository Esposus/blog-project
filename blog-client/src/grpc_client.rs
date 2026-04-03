use crate::blog::blog_service_client::BlogServiceClient;
use crate::blog::{
    CreatePostRequest, DeletePostRequest, GetPostRequest, ListPostsRequest, LoginRequest,
    RegisterRequest, UpdatePostRequest,
};
use crate::error::BlogClientError;
use tonic::transport::Channel;

pub struct GrpcClient {
    channel: Channel,
    token: Option<String>,
}

impl GrpcClient {
    pub async fn new(addr: String) -> Result<Self, BlogClientError> {
        let channel = Channel::from_shared(addr)
            .map_err(|e| BlogClientError::Transport(e.to_string()))?
            .connect()
            .await
            .map_err(|e| BlogClientError::Transport(e.to_string()))?;
        Ok(Self {
            channel,
            token: None,
        })
    }

    pub fn set_token(&mut self, token: String) {
        self.token = Some(token);
    }

    pub fn get_token(&self) -> Option<&String> {
        self.token.as_ref()
    }

    // Клиент без аутентификации (для register, login, get, list)
    fn client(&self) -> BlogServiceClient<Channel> {
        BlogServiceClient::new(self.channel.clone())
    }

    // Клиент с JWT-токеном в metadata
    fn client_with_auth(
        &self,
    ) -> BlogServiceClient<
        tonic::service::interceptor::InterceptedService<
            Channel,
            impl Fn(tonic::Request<()>) -> Result<tonic::Request<()>, tonic::Status> + Clone,
        >,
    > {
        let token = self.token.clone().unwrap_or_default();
        let interceptor = move |mut req: tonic::Request<()>| {
            if !token.is_empty() {
                let value = format!("Bearer {}", token).parse().unwrap();
                req.metadata_mut().insert("authorization", value);
            }
            Ok(req)
        };
        BlogServiceClient::with_interceptor(self.channel.clone(), interceptor)
    }

    pub async fn register(
        &mut self,
        username: String,
        email: String,
        password: String,
    ) -> Result<crate::blog::AuthResponse, BlogClientError> {
        let req = RegisterRequest {
            username,
            email,
            password,
        };
        let resp = self.client().register(req).await?.into_inner();
        Ok(resp)
    }

    pub async fn login(
        &mut self,
        username: String,
        password: String,
    ) -> Result<crate::blog::AuthResponse, BlogClientError> {
        let req = LoginRequest { username, password };
        let resp = self.client().login(req).await?.into_inner();
        Ok(resp)
    }

    pub async fn create_post(
        &mut self,
        title: String,
        content: String,
    ) -> Result<crate::blog::PostResponse, BlogClientError> {
        let req = CreatePostRequest { title, content };
        let resp = self.client_with_auth().create_post(req).await?.into_inner();
        Ok(resp)
    }

    pub async fn get_post(
        &mut self,
        id: i64,
    ) -> Result<crate::blog::PostResponse, BlogClientError> {
        let req = GetPostRequest { id };
        let resp = self.client().get_post(req).await?.into_inner();
        Ok(resp)
    }

    pub async fn update_post(
        &mut self,
        id: i64,
        title: String,
        content: String,
    ) -> Result<crate::blog::PostResponse, BlogClientError> {
        let req = UpdatePostRequest { id, title, content };
        let resp = self.client_with_auth().update_post(req).await?.into_inner();
        Ok(resp)
    }

    pub async fn delete_post(&mut self, id: i64) -> Result<(), BlogClientError> {
        let req = DeletePostRequest { id };
        self.client_with_auth().delete_post(req).await?;
        Ok(())
    }

    pub async fn list_posts(
        &mut self,
        limit: i32,
        offset: i32,
    ) -> Result<crate::blog::ListPostsResponse, BlogClientError> {
        let req = ListPostsRequest { limit, offset };
        let resp = self.client().list_posts(req).await?.into_inner();
        Ok(resp)
    }
}
