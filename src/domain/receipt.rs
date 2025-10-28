use serde::{Serialize, Deserialize};
use chrono::NaiveDate;
use schemars::JsonSchema;
use crate::domain::common::{PartyStruct, ItemStruct};

#[derive(Serialize, Deserialize, Debug, Clone, JsonSchema)]
#[allow(unused)]
#[schemars(deny_unknown_fields)]
pub struct ReceiptStruct {
    pub receipt_number: String,
    pub receipt_date: NaiveDate,
    pub vendor: PartyStruct,
    pub items: Vec<ItemStruct>,
    pub subtotal: f64,
    pub tax_amount: f64,
    pub total_paid: f64,
    pub payment_method: Option<String>,
}
