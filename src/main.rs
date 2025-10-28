mod domain;
mod service;
mod utils;
mod error;
mod handler;

use actix_web::{get, web, App, HttpServer, Responder};
use dotenv::dotenv;
use crate::handler::document_processor_handler::document_processor_handler;
use crate::service::document_processor_service::DocumentProcessorService;

#[get("/")]
async fn hello() -> impl Responder {
    "Hello world"
}

#[actix_web::main]
async fn main()-> std::io::Result<()> {
    dotenv().ok();
    env_logger::init();
    println!("Starting server");

    let document_processor_service = DocumentProcessorService::new(
        std::env::var("GEMINI_API_KEY")
            .expect("GEMINI_API_KEY must be set")
    );

    HttpServer::new(move || App::new()
        .app_data(web::Data::new(document_processor_service.clone()))
        .service(document_processor_handler))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}