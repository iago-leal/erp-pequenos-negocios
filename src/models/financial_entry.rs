use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Company, Customer, Supplier};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    Receivable,
    Payable,
}

#[model]
pub struct FinancialEntry {
    pub id: u64,
    pub company_id: u64,
    pub kind: EntryKind,
    pub description: String,
    pub amount: Decimal,
    pub due_on: Date,
    pub paid_on: Option<Date>,
    pub customer_id: Option<u64>,
    pub supplier_id: Option<u64>,
    pub sale_id: Option<u64>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub company: BelongsTo<Company>,
    #[belongs_to]
    pub customer: BelongsTo<Option<Customer>>,
    #[belongs_to]
    pub supplier: BelongsTo<Option<Supplier>>,
}

impl FinancialEntry {
    pub fn is_open() -> Condition {
        FinancialEntry::paid_on.is_null()
    }

    pub fn is_overdue(today: Date) -> Condition {
        FinancialEntry::is_open() & FinancialEntry::due_on.lt(today)
    }

    pub fn is_paid(&self) -> bool {
        self.paid_on.is_some()
    }
}

#[factory(FinancialEntry)]
pub struct FinancialEntryFactory;

impl FinancialEntryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<FinancialEntry> {
        create!(FinancialEntry {
            company: Company::factory(),
            kind: EntryKind::Payable,
            description: fake.sentence(),
            amount: fake.decimal(10..500, 2),
            due_on: fake.future_date(30.days()),
        })
    }

    pub fn receivable(self) -> Self {
        self.state(|entry, _| entry.kind(EntryKind::Receivable))
    }

    pub fn paid(self) -> Self {
        self.state(|entry, _| entry.paid_on(laravel::time::today()))
    }
}
