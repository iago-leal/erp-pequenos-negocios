use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::Company;

#[model]
pub struct Product {
    pub id: u64,
    pub company_id: u64,
    pub name: String,
    pub sku: Option<String>,
    #[default]
    pub unit: String,
    pub price: Decimal,
    #[default]
    pub cost: Decimal,
    #[default]
    pub stock: Decimal,
    #[default]
    pub min_stock: Decimal,
    #[default]
    pub active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub company: BelongsTo<Company>,
}

impl Product {
    pub fn matching(term: &str) -> Condition {
        Product::name.contains(term) | Product::sku.contains(term)
    }

    pub fn is_low_on_stock() -> Condition {
        Product::active.eq(true) & Product::stock.le(Product::min_stock)
    }
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            company: Company::factory(),
            name: fake.words(2),
            sku: fake.unique().alphanumeric(8),
            price: fake.decimal(5..200, 2),
            cost: fake.decimal(1..5, 2),
            stock: Decimal::from(100),
        })
    }

    pub fn out_of_stock(self) -> Self {
        self.state(|product, _| product.stock(Decimal::from(0)))
    }
}
