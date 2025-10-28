use crate::domain::document::Parsable;
use crate::error::parse::ParseError;
use crate::utils::mime::detect_mime_type;
use base64;
use base64::{engine::general_purpose, Engine as _};
use log::info;
use reqwest::{Client, StatusCode};
use serde_json::{json, Value};

#[derive(Clone)]
pub struct DocumentProcessorService {
    client: Client,
    api_key: String,
    generate_api_url: String
}

impl DocumentProcessorService {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            generate_api_url: "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent".into(),
        }
    }
    pub async fn process_document<T>(&self, document: &T, file_bytes: &[u8]) -> Result<Value, ParseError>
    where
        T: Parsable + Sync + Send + Clone,
    {
        let mime_type = detect_mime_type(file_bytes)?;

        let base64_file = general_purpose::STANDARD.encode(file_bytes);
        let prompt = "Extract the information from the document.";
        let request_json = json!({
            "contents": [
                {
                    "parts": [
                        { "text": prompt },
                        {
                            "inline_data": {
                                "data": base64_file,
                                "mime_type": mime_type
                            }
                        }
                    ]
                }
            ],
            "generationConfig": {
                "responseSchema": document.get_structure(),
                "responseMimeType": "application/json"
            }

        });

        let res = self.client.post(&self.generate_api_url)
            .header("x-goog-api-key", &self.api_key)
            .json(&request_json)
            .send()
            .await?;

        if res.status() != StatusCode::OK {
            let response_status = res.status().clone();
            let response_text = res.text().await?;
            info!("Generate content failed with status {}. {}", &response_status, &response_text);
            return Err(format!("Generate content failed with status {}", &response_status.as_str()).into());
        }

        Ok(res.json::<Value>().await?)
    }
}
