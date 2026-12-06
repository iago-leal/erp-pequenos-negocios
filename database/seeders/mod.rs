use laravel::db::seeder;
use laravel::model::create;
use laravel::numeric::Decimal;

use crate::actions::subscriptions;
use crate::models::{Company, Customer, Product, Supplier, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let company = create!(Company {
        name: "Mercearia Exemplo",
        document: "12.345.678/0001-90",
        trial_ends_on: subscriptions::trial_end()?,
    })
    .await?;

    create!(User::factory() {
        company: &company,
        name: "Administrador",
        email: "admin@example.com",
    })
    .await?;

    Customer::factory().count(5).recycle(&company).create().await?;
    Supplier::factory().count(3).recycle(&company).create().await?;

    create!([
        Product {
            company: &company,
            name: "Café torrado 500 g",
            sku: "CAF-500",
            price: "24.90".parse::<Decimal>()?,
            cost: "15.00".parse::<Decimal>()?,
            stock: Decimal::from(40),
            min_stock: Decimal::from(10),
        },
        Product {
            company: &company,
            name: "Açúcar cristal 1 kg",
            sku: "ACU-1KG",
            price: "5.49".parse::<Decimal>()?,
            cost: "3.20".parse::<Decimal>()?,
            stock: Decimal::from(8),
            min_stock: Decimal::from(12),
        },
        Product {
            company: &company,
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
