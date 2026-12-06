use laravel::model::{create, update};
use laravel::numeric::Decimal;

use crate::models::{MovementKind, Product, StockMovement};

pub struct Movement<'a> {
    pub company_id: u64,
    pub product_id: u64,
    pub kind: MovementKind,
    pub quantity: Decimal,
    pub supplier_id: Option<u64>,
    pub sale_id: Option<u64>,
    pub unit_cost: Option<Decimal>,
    pub notes: Option<&'a str>,
}

impl Movement<'_> {
    pub fn new(company_id: u64, product_id: u64, kind: MovementKind, quantity: Decimal) -> Self {
        Self {
            company_id,
            product_id,
            kind,
            quantity,
            supplier_id: None,
            sale_id: None,
            unit_cost: None,
            notes: None,
        }
    }
}

pub async fn record(movement: Movement<'_>) -> laravel::Result<StockMovement> {
    let quantity = movement.quantity.clone();

    let stock_movement = create!(StockMovement {
        company_id: movement.company_id,
        product_id: movement.product_id,
        kind: movement.kind,
        quantity: movement.quantity,
        supplier_id: movement.supplier_id,
        sale_id: movement.sale_id,
        unit_cost: movement.unit_cost,
        notes: movement.notes.map(str::to_owned),
    })
    .await?;

    update!(Product::query().filter(
        Product::id.eq(stock_movement.product_id) & Product::company_id.eq(stock_movement.company_id)
    ) {
        stock += quantity,
    })
    .await?;

    Ok(stock_movement)
}
