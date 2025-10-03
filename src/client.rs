use reqwest::Client;
use serde_json::json;
use crate::types::{ChatMessage, ChatResponse};

pub struct GHModels {
    client: Client,
    token: String,
    base_url: String,
}

impl GHModels {
    pub fn new(token: String) -> Self {
        GHModels {
            client: Client::new(),
            token,
            base_url: "https://models.github.ai/inference/chat/completions".to_string(),
        }
    }

    pub async fn chat_completion(
        &self,
        model: &str,
        messages: Vec<ChatMessage>,
        temperature: f32,
        max_tokens: usize,
        top_p: f32,
    ) -> Result<ChatResponse, reqwest::Error> {
        let body = json!({
            "model": model,
            "messages": messages,
            "temperature": temperature,
            "max_tokens": max_tokens,
            "top_p": top_p
        });

        let res = self.client
            .post(&self.base_url)
            .bearer_auth(&self.token)
            .json(&body)
            .send()
            .await?;

        let parsed = res.json::<ChatResponse>().await?;
        Ok(parsed)
    }
}
