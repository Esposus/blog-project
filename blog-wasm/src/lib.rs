use serde::{Deserialize, Serialize};
use serde_wasm_bindgen::to_value;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{window, Headers, Request, RequestInit, Response};

#[derive(Serialize, Deserialize)]
struct AuthResponse {
    token: String,
    user: User,
}

#[derive(Serialize, Deserialize)]
struct User {
    id: i64,
    username: String,
    email: String,
    created_at: String,
}

#[wasm_bindgen]
pub struct BlogApp {
    api_url: String,
    token: Option<String>,
}

#[wasm_bindgen]
impl BlogApp {
    #[wasm_bindgen(constructor)]
    pub fn new(api_url: String) -> BlogApp {
        let token = Self::load_token_from_storage();
        BlogApp { api_url, token }
    }

    fn load_token_from_storage() -> Option<String> {
        let storage = window().unwrap().local_storage().unwrap().unwrap();
        storage.get_item("blog_token").ok().flatten()
    }

    fn save_token_to_storage(token: &str) {
        let storage = window().unwrap().local_storage().unwrap().unwrap();
        storage.set_item("blog_token", token).unwrap();
    }

    fn clear_token_from_storage() {
        let storage = window().unwrap().local_storage().unwrap().unwrap();
        storage.remove_item("blog_token").unwrap();
    }

    fn set_token(&mut self, token: String) {
        self.token = Some(token.clone());
        Self::save_token_to_storage(&token);
    }

    fn get_auth_header(&self) -> Option<String> {
        self.token.as_ref().map(|t| format!("Bearer {}", t))
    }

    async fn request(
        &self,
        method: &str,
        path: &str,
        body: Option<&JsValue>,
    ) -> Result<JsValue, String> {
        let url = format!("{}{}", self.api_url, path);
        let opts = RequestInit::new();
        opts.set_method(method);
        opts.set_mode(web_sys::RequestMode::Cors);

        if let Some(auth) = self.get_auth_header() {
            let headers = Headers::new().map_err(|_| "Failed to create headers")?;
            headers
                .set("Authorization", &auth)
                .map_err(|_| "Failed to set auth header")?;
            opts.set_headers(&headers);
        }

        if let Some(body_val) = body {
            opts.set_body(body_val); // убрали Some()
            let headers = Headers::new().map_err(|_| "Failed to create headers")?;
            headers
                .set("Content-Type", "application/json")
                .map_err(|_| "Failed to set content-type")?;
            opts.set_headers(&headers);
        }

        let request = Request::new_with_str_and_init(&url, &opts)
            .map_err(|e| format!("Failed to create request: {:?}", e))?;

        let window = window().ok_or("No window")?;
        let resp_value = wasm_bindgen_futures::JsFuture::from(window.fetch_with_request(&request))
            .await
            .map_err(|e| format!("Fetch error: {:?}", e))?;
        let resp: Response = resp_value.dyn_into().map_err(|_| "Invalid response")?;

        if !resp.ok() {
            let status = resp.status();
            let text = wasm_bindgen_futures::JsFuture::from(resp.text().map_err(|_| "No text")?)
                .await
                .unwrap_or_else(|_| JsValue::from_str(""));
            let text_str = text.as_string().unwrap_or_default();
            return Err(format!("HTTP {}: {}", status, text_str));
        }

        let json = wasm_bindgen_futures::JsFuture::from(resp.json().map_err(|_| "Invalid JSON")?)
            .await
            .map_err(|e| format!("JSON parse error: {:?}", e))?;
        Ok(json)
    }

    pub async fn register(
        &mut self,
        username: String,
        email: String,
        password: String,
    ) -> Result<JsValue, JsValue> {
        let body = to_value(&serde_json::json!({
            "username": username,
            "email": email,
            "password": password
        }))
        .unwrap();
        let json = self
            .request("POST", "/api/auth/register", Some(&body))
            .await
            .map_err(|e| JsValue::from_str(&e))?;
        let resp: AuthResponse =
            serde_wasm_bindgen::from_value(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
        self.set_token(resp.token);
        Ok(to_value(&resp.user).unwrap())
    }

    pub async fn login(&mut self, username: String, password: String) -> Result<JsValue, JsValue> {
        let body = to_value(&serde_json::json!({
            "username": username,
            "password": password
        }))
        .unwrap();
        let json = self
            .request("POST", "/api/auth/login", Some(&body))
            .await
            .map_err(|e| JsValue::from_str(&e))?;
        let resp: AuthResponse =
            serde_wasm_bindgen::from_value(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
        self.set_token(resp.token);
        Ok(to_value(&resp.user).unwrap())
    }

    pub fn logout(&mut self) {
        self.token = None;
        Self::clear_token_from_storage();
    }

    pub fn is_authenticated(&self) -> bool {
        self.token.is_some()
    }

    pub async fn list_posts(&self, limit: i32, offset: i32) -> Result<JsValue, JsValue> {
        let path = format!("/api/posts?limit={}&offset={}", limit, offset);
        let json = self
            .request("GET", &path, None)
            .await
            .map_err(|e| JsValue::from_str(&e))?;
        Ok(json)
    }

    pub async fn create_post(&self, title: String, content: String) -> Result<JsValue, JsValue> {
        let body = to_value(&serde_json::json!({ "title": title, "content": content })).unwrap();
        let json = self
            .request("POST", "/api/posts", Some(&body))
            .await
            .map_err(|e| JsValue::from_str(&e))?;
        Ok(json)
    }

    pub async fn update_post(
        &self,
        id: i64,
        title: String,
        content: String,
    ) -> Result<JsValue, JsValue> {
        let path = format!("/api/posts/{}", id);
        let body = to_value(&serde_json::json!({ "title": title, "content": content })).unwrap();
        let json = self
            .request("PUT", &path, Some(&body))
            .await
            .map_err(|e| JsValue::from_str(&e))?;
        Ok(json)
    }

    pub async fn delete_post(&self, id: i64) -> Result<(), JsValue> {
        let path = format!("/api/posts/{}", id);
        self.request("DELETE", &path, None)
            .await
            .map_err(|e| JsValue::from_str(&e))?;
        Ok(())
    }
}
