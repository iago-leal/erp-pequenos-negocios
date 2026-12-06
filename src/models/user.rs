use laravel::auth::{Access, Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Company;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    #[default]
    Owner,
    Member,
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub company_id: u64,
    pub name: String,
    pub email: String,
    #[default]
    pub role: Role,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub company: BelongsTo<Company>,
}

impl User {
    pub fn is_owner(&self) -> bool {
        self.role == Role::Owner
    }

    /// Records of other companies answer as missing, so their IDs reveal nothing.
    pub fn reach(&self, company_id: u64) -> Access {
        if self.company_id == company_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            company: Company::factory(),
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn member(self) -> Self {
        self.state(|user, _| user.role(Role::Member))
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn manage_team(user: &User) -> bool {
        user.is_owner()
    }

    pub fn delete(user: &User, member: &User) -> Access {
        if user.id == member.id {
            return Access::deny("Você não pode remover a si mesmo.");
        }

        if !user.is_owner() {
            return Access::deny("Só o responsável pela empresa pode gerenciar a equipe.");
        }

        user.reach(member.company_id)
    }

    pub fn reset_password(user: &User, member: &User) -> Access {
        if !user.is_owner() {
            return Access::deny("Só o responsável pela empresa pode redefinir senhas.");
        }

        if user.id == member.id {
            return Access::deny("Para trocar a sua senha, use \"Alterar senha\" no menu.");
        }

        user.reach(member.company_id)
    }
}
