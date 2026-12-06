use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Company;

#[model]
pub struct Customer {
    pub id: u64,
    pub company_id: u64,
    pub name: String,
    pub document: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub company: BelongsTo<Company>,
}

impl Customer {
    pub fn matching(term: &str) -> Condition {
        Customer::name.contains(term) | Customer::document.contains(term) | Customer::email.contains(term)
    }
}

#[factory(Customer)]
pub struct CustomerFactory;

impl CustomerFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Customer> {
        create!(Customer {
            company: Company::factory(),
            name: fake.name(),
            email: fake.unique().email(),
            phone: fake.phone_number(),
        })
    }
}
