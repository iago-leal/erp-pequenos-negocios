use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Company, Customer, Product};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SaleStatus {
    Completed,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Cash,
    Pix,
    DebitCard,
    CreditCard,
    BankSlip,
    StoreCredit,
}

impl PaymentMethod {
    pub fn is_paid_on_sale(self) -> bool {
        matches!(self, Self::Cash | Self::Pix | Self::DebitCard)
    }
}

#[model]
pub struct Sale {
    pub id: u64,
    pub company_id: u64,
    pub customer_id: Option<u64>,
    #[default]
    pub status: SaleStatus,
    pub sold_on: Date,
    pub subtotal: Decimal,
    #[default]
    pub discount: Decimal,
    pub total: Decimal,
    pub payment_method: PaymentMethod,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub company: BelongsTo<Company>,
    #[belongs_to]
    pub customer: BelongsTo<Option<Customer>>,
    #[has_many]
    pub items: HasMany<SaleItem>,
}

impl Sale {
    pub fn is_cancelled(&self) -> bool {
        self.status == SaleStatus::Cancelled
    }
}

#[model]
pub struct SaleItem {
    pub id: u64,
    pub sale_id: u64,
    pub product_id: u64,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub total: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
}

#[factory(Sale)]
pub struct SaleFactory;

impl SaleFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Sale> {
        create!(Sale {
            company: Company::factory(),
            sold_on: laravel::time::today(),
            subtotal: Decimal::from(100),
            total: Decimal::from(100),
            payment_method: PaymentMethod::Cash,
        })
    }
}
