use laravel::auth::policy;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Company {
    pub id: u64,
    pub name: String,
    pub document: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub users: HasMany<User>,
}

#[factory(Company)]
pub struct CompanyFactory;

impl CompanyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Company> {
        create!(Company { name: fake.company() })
    }
}

pub struct CompanyPolicy;

#[policy]
impl CompanyPolicy {
    pub fn update(user: &User) -> bool {
        user.is_owner()
    }

    pub fn delete(user: &User) -> bool {
        user.is_owner()
    }
}
