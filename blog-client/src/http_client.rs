use crate::error::BlogClientError;
use reqwest::Client;
use serde_json::json;

#[derive(Clone)]
pub struct HttpClient {
    client: Client,
    base_url: String,
    token: Option<String>,
}

impl HttpClient {
    pub fn new(base_url: String) -> Self {
        Self {
            client: Client::new(),
            base_url,
            token: None,
        }
    }

    pub fn set_token(&mut self, token: String) {
        self.token = Some(token);
    }

    pub fn get_token(&self) -> Option<&String> {
        self.token.as_ref()
    }

    async fn request<T: serde::de::DeserializeOwned>(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> Result<T, BlogClientError> {
        let url = format!("{}{}", self.base_url, path);
        let mut req = self.client.request(method, &url);
        if let Some(token) = &self.token {
            req = req.bearer_auth(token);
        }
        if let Some(body) = body {
            req = req.json(&body);
        }
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            Ok(resp.json().await?)
        } else {
            let text = resp.text().await.unwrap_or_default();
            match status.as_u16() {
                401 => Err(BlogClientError::Unauthorized),
                404 => Err(BlogClientError::NotFound),
                _ => Err(BlogClientError::Transport(format!(
                    "HTTP {}: {}",
                    status, text
                ))),
            }
        }
    }

    pub async fn register(
        &self,
        username: &str,
        email: &str,
        password: &str,
    ) -> Result<serde_json::Value, BlogClientError> {
        let body = json!({ "username": username, "email": email, "password": password });
        self.request(reqwest::Method::POST, "/api/auth/register", Some(body))
            .await
    }

    pub async fn login(
        &self,
        username: &str,
        password: &str,
    ) -> Result<serde_json::Value, BlogClientError> {
        let body = json!({ "username": username, "password": password });
        self.request(reqwest::Method::POST, "/api/auth/login", Some(body))
            .await
    }

    pub async fn create_post(
        &self,
        title: &str,
        content: &str,
    ) -> Result<serde_json::Value, BlogClientError> {
        let body = json!({ "title": title, "content": content });
        self.request(reqwest::Method::POST, "/api/posts", Some(body))
            .await
    }

    pub async fn get_post(&self, id: i64) -> Result<serde_json::Value, BlogClientError> {
        self.request(reqwest::Method::GET, &format!("/api/posts/{}", id), None)
            .await
    }

    pub async fn update_post(
        &self,
        id: i64,
        title: &str,
        content: &str,
    ) -> Result<serde_json::Value, BlogClientError> {
        let body = json!({ "title": title, "content": content });
        self.request(
            reqwest::Method::PUT,
            &format!("/api/posts/{}", id),
            Some(body),
        )
        .await
    }

    pub async fn delete_post(&self, id: i64) -> Result<(), BlogClientError> {
        self.request::<serde_json::Value>(
            reqwest::Method::DELETE,
            &format!("/api/posts/{}", id),
            None,
        )
        .await?;
        Ok(())
    }

    pub async fn list_posts(
        &self,
        limit: i32,
        offset: i32,
    ) -> Result<serde_json::Value, BlogClientError> {
        let path = format!("/api/posts?limit={}&offset={}", limit, offset);
        self.request(reqwest::Method::GET, &path, None).await
    }
}
