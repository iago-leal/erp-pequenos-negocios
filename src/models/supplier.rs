use laravel::db::Condition;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Supplier {
    pub id: u64,
    pub name: String,
    pub document: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Supplier {
    pub fn matching(term: &str) -> Condition {
        Supplier::name.contains(term) | Supplier::document.contains(term) | Supplier::email.contains(term)
    }
}

#[factory(Supplier)]
pub struct SupplierFactory;

impl SupplierFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Supplier> {
        create!(Supplier {
            name: fake.company(),
            email: fake.unique().email(),
            phone: fake.phone_number(),
        })
    }
}
