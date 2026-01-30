use reqwest::{Client, ClientBuilder, Response};
use std::time::Duration;

#[derive(Clone)]
pub struct HttpClient {
    client: Client,
}

impl HttpClient {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let client = ClientBuilder::new()
            .cookie_store(true)
            .timeout(Duration::from_secs(30))
            .build()?;
        
        Ok(Self {
            client,
        })
    }
    
    pub async fn get(&self, url: &str) -> Result<Response, Box<dyn std::error::Error>> {
        let response = self.client.get(url).send().await?;
        Ok(response)
    }
    
    #[allow(dead_code)]
    pub async fn post(&self, url: &str, body: &serde_json::Value) -> Result<Response, Box<dyn std::error::Error>> {
        let response = self.client.post(url)
            .json(body)
            .send()
            .await?;
        Ok(response)
    }
    
    pub async fn post_form(&self, url: &str, form: &[(String, String)]) -> Result<Response, Box<dyn std::error::Error>> {
        let response = self.client.post(url)
            .form(form)
            .send()
            .await?;
        Ok(response)
    }
}
