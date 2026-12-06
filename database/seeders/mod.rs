use laravel::db::seeder;
use laravel::model::create;
use laravel::numeric::Decimal;

use crate::models::{Customer, Product, Supplier, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Administrador",
        email: "admin@example.com",
    })
    .await?;

    Customer::factory().count(5).create().await?;
    Supplier::factory().count(3).create().await?;

    create!([
        Product {
            name: "Café torrado 500 g",
            sku: "CAF-500",
            price: "24.90".parse::<Decimal>()?,
            cost: "15.00".parse::<Decimal>()?,
            stock: Decimal::from(40),
            min_stock: Decimal::from(10),
        },
        Product {
            name: "Açúcar cristal 1 kg",
            sku: "ACU-1KG",
            price: "5.49".parse::<Decimal>()?,
            cost: "3.20".parse::<Decimal>()?,
            stock: Decimal::from(8),
            min_stock: Decimal::from(12),
        },
        Product {
            name: "Queijo minas",
            sku: "QJM-KG",
            unit: "KG",
            price: "42.00".parse::<Decimal>()?,
            cost: "28.00".parse::<Decimal>()?,
            stock: "6.5".parse::<Decimal>()?,
            min_stock: Decimal::from(2),
        },
    ])
    .await?;

    Ok(())
}
