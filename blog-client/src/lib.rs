pub mod error;
pub mod grpc_client;
pub mod http_client;

use error::BlogClientError;

pub mod blog {
    tonic::include_proto!("blog");
}

#[derive(Clone)]
pub enum Transport {
    Http(String), // base URL, e.g. "http://localhost:8080"
    Grpc(String), // address, e.g. "http://localhost:50051"
}

pub struct BlogClient {
    #[allow(dead_code)]
    transport: Transport,
    http: Option<http_client::HttpClient>,
    grpc: Option<grpc_client::GrpcClient>,
    token: Option<String>,
}

impl BlogClient {
    pub async fn new(transport: Transport) -> Result<Self, BlogClientError> {
        let (http, grpc) = match &transport {
            Transport::Http(url) => (Some(http_client::HttpClient::new(url.clone())), None),
            Transport::Grpc(addr) => (
                None,
                Some(grpc_client::GrpcClient::new(addr.clone()).await?),
            ),
        };
        Ok(Self {
            transport,
            http,
            grpc,
            token: None,
        })
    }

    pub fn set_token(&mut self, token: String) {
        self.token = Some(token.clone());
        if let Some(http) = &mut self.http {
            http.set_token(token.clone());
        }
        if let Some(grpc) = &mut self.grpc {
            grpc.set_token(token);
        }
    }

    pub fn get_token(&self) -> Option<&String> {
        self.token.as_ref()
    }

    pub async fn register(
        &mut self,
        username: &str,
        email: &str,
        password: &str,
    ) -> Result<(), BlogClientError> {
        let resp = match &mut self.http {
            Some(http) => http.register(username, email, password).await?,
            None => {
                let grpc = self.grpc.as_mut().unwrap();
                let resp = grpc
                    .register(
                        username.to_string(),
                        email.to_string(),
                        password.to_string(),
                    )
                    .await?;
                serde_json::to_value(&resp).unwrap()
            }
        };
        let token = resp
            .get("token")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        self.set_token(token);
        Ok(())
    }

    pub async fn login(&mut self, username: &str, password: &str) -> Result<(), BlogClientError> {
        let resp = match &mut self.http {
            Some(http) => http.login(username, password).await?,
            None => {
                let grpc = self.grpc.as_mut().unwrap();
                let resp = grpc
                    .login(username.to_string(), password.to_string())
                    .await?;
                serde_json::to_value(&resp).unwrap()
            }
        };
        let token = resp
            .get("token")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        self.set_token(token);
        Ok(())
    }

    pub async fn create_post(
        &mut self,
        title: &str,
        content: &str,
    ) -> Result<serde_json::Value, BlogClientError> {
        match &mut self.http {
            Some(http) => http.create_post(title, content).await,
            None => {
                let grpc = self.grpc.as_mut().unwrap();
                let resp = grpc
                    .create_post(title.to_string(), content.to_string())
                    .await?;
                Ok(serde_json::to_value(&resp).unwrap())
            }
        }
    }

    pub async fn get_post(&mut self, id: i64) -> Result<serde_json::Value, BlogClientError> {
        match &mut self.http {
            Some(http) => http.get_post(id).await,
            None => {
                let grpc = self.grpc.as_mut().unwrap();
                let resp = grpc.get_post(id).await?;
                Ok(serde_json::to_value(&resp).unwrap())
            }
        }
    }

    pub async fn update_post(
        &mut self,
        id: i64,
        title: &str,
        content: &str,
    ) -> Result<serde_json::Value, BlogClientError> {
        match &mut self.http {
            Some(http) => http.update_post(id, title, content).await,
            None => {
                let grpc = self.grpc.as_mut().unwrap();
                let resp = grpc
                    .update_post(id, title.to_string(), content.to_string())
                    .await?;
                Ok(serde_json::to_value(&resp).unwrap())
            }
        }
    }

    pub async fn delete_post(&mut self, id: i64) -> Result<(), BlogClientError> {
        match &mut self.http {
            Some(http) => http.delete_post(id).await,
            None => {
                let grpc = self.grpc.as_mut().unwrap();
                grpc.delete_post(id).await?;
                Ok(())
            }
        }
    }

    pub async fn list_posts(
        &mut self,
        limit: i32,
        offset: i32,
    ) -> Result<serde_json::Value, BlogClientError> {
        match &mut self.http {
            Some(http) => http.list_posts(limit, offset).await,
            None => {
                let grpc = self.grpc.as_mut().unwrap();
                let resp = grpc.list_posts(limit, offset).await?;
                Ok(serde_json::to_value(&resp).unwrap())
            }
        }
    }
}
