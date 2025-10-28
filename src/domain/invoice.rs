use crate::domain::common::{ItemStruct, PartyStruct};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use schemars::{JsonSchema};

#[derive(Serialize, Deserialize, Debug, Clone, JsonSchema)]
#[allow(unused)]
#[schemars(deny_unknown_fields)]
pub struct InvoiceStruct {
    pub invoice_number: String,
    pub invoice_date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    pub vendor: PartyStruct,
    pub customer: Option<PartyStruct>,
    pub items: Vec<ItemStruct>,
    pub subtotal: f64,
    pub tax_amount: f64,
    pub total: f64,
    pub payment_method: Option<String>,
}
