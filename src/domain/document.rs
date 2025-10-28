use serde::{Serialize, Deserialize};
use crate::domain::invoice::InvoiceStruct;
use crate::domain::receipt::ReceiptStruct;
use crate::utils;

pub trait Parsable {
    fn get_structure(&self) -> serde_json::Value;
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "doc_type", content = "content")]
pub enum Document {
    Invoice,
    Receipt,
    Other
}

impl Document {
    pub fn get_type(str: &str) -> Self {
        match str {
            "invoice" => Document::Invoice,
            "receipt" => Document::Receipt,
            _ => Document::Other
        }
    }

    fn get_receipt_structure() -> serde_json::Value {
        utils::json_schema::get_json_schema::<ReceiptStruct>().unwrap()
    }

    fn get_invoice_structure() -> serde_json::Value {
        utils::json_schema::get_json_schema::<InvoiceStruct>().unwrap()
    }

}

impl Parsable for Document {
    fn get_structure(&self) -> serde_json::Value {
        match self {
            Document::Invoice => Document::get_invoice_structure(),
            Document::Receipt => Document::get_receipt_structure(),
            _ => serde_json::json!({})
        }
    }
}
