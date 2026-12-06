use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Company, Product, Supplier};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MovementKind {
    Entry,
    Exit,
    Adjustment,
    Sale,
    SaleCancellation,
}

#[model]
pub struct StockMovement {
    pub id: u64,
    pub company_id: u64,
    pub product_id: u64,
    pub supplier_id: Option<u64>,
    pub sale_id: Option<u64>,
    pub kind: MovementKind,
    pub quantity: Decimal,
    pub unit_cost: Option<Decimal>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub company: BelongsTo<Company>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to]
    pub supplier: BelongsTo<Option<Supplier>>,
}
