use crate::domain::Document;
use crate::service::document_processor_service::DocumentProcessorService;
use actix_multipart::Multipart;
use actix_web::web::BytesMut;
use actix_web::{post, web, Error, HttpResponse};
use futures_util::{StreamExt, TryStreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Serialize, Deserialize, Debug)]
struct DocumentProcessResponse {
    content: Value,
    token_usage: Value
}

#[post("/process-document/{document_type}")]
async fn document_processor_handler(
    service: web::Data<DocumentProcessorService>,
    mut payload: Multipart,
    document_type: web::Path<String>
) -> Result<HttpResponse, Error>{

    let mut files = Vec::new();
    println!("{:?}", document_type);
    while let Some(field) = payload.try_next().await? {
        println!("Field name: {:?}", field.name());

        if let Some(name) = field.name() {
            if name == "files" {
                let content_disposition = field.content_disposition();

                let filename = content_disposition
                    .and_then(|cd| cd.get_filename())
                    .map(|name| name.to_string())
                    .unwrap_or_else(|| "unknown_filename".to_string());

                let mut file_bytes = BytesMut::new();

                let mut field = field;

                while let Some(chunk) = field.next().await {
                    let chunk = chunk?;
                    file_bytes.extend_from_slice(&chunk);
                }

                println!("Read {} bytes for file {}", file_bytes.len(), filename);

                files.push((filename, file_bytes));
            }
        }
    }

    let mut results: Vec<DocumentProcessResponse> = Vec::new();

    for file in &files {
        let file_bytes = &file.1;

        let result = service.process_document(
            &Document::get_type(document_type.as_str()),
            &file_bytes
        ).await;

        match result {
            Ok(result) => {
                let token_usage = result.get("usageMetadata").unwrap();
                let raw_text = result.get("candidates").unwrap()[0]
                    .get("content").unwrap()
                    .get("parts").unwrap()[0]
                    .get("text").unwrap()
                    .as_str().unwrap();

                let parsed_content: Value = serde_json::from_str(raw_text)
                    .expect("Failed to parse JSON string in content");


                results.push(DocumentProcessResponse {
                    content: parsed_content,
                    token_usage: token_usage.clone(),
                });
            },
            _ => continue
        }
    }

    // call something to save the token usages
    let response = json!({
        "answers": results
    });
    Ok(HttpResponse::Ok().json(response))
}