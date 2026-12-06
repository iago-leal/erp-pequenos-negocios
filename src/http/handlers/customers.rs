use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::filters::Search;
use crate::models::{Customer, User};

#[laravel::input(fills = Customer)]
#[validate(authenticated)]
pub struct CustomerForm {
    #[validate(
        required.message("Informe o nome."),
        max_length(255).message("Use no máximo :max caracteres.")
    )]
    pub name: String,
    #[validate(max_length(18).message("Use no máximo :max caracteres."))]
    pub document: Option<String>,
    #[validate(
        email.message("Informe um e-mail válido."),
        max_length(255).message("Use no máximo :max caracteres.")
    )]
    pub email: Option<String>,
    #[validate(max_length(20).message("Use no máximo :max caracteres."))]
    pub phone: Option<String>,
    #[validate(max_length(255).message("Use no máximo :max caracteres."))]
    pub address: Option<String>,
    #[validate(max_length(2000).message("Use no máximo :max caracteres."))]
    pub notes: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>, Query(filters): Query<Search>) -> laravel::Result<Page> {
    let customers = Customer::query()
        .filter(Customer::company_id.eq(user.company_id))
        .filter(filters.search.as_deref().map(Customer::matching))
        .order_by(Customer::name)
        .order_by(Customer::id)
        .paginate(20)
        .await?
        .appends(&filters);

    Ok(inertia::render("Customers/Index", props! { customers, filters }))
}

pub async fn create() -> Page {
    inertia::render("Customers/Form", props! {})
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CustomerForm>,
) -> laravel::Result<Redirect> {
    create!(Customer {
        company_id: user.company_id,
        ..input
    })
    .await?;

    inertia::flash("success", "Cliente cadastrado.")?;

    Ok(redirect!(index))
}

pub async fn edit(Authenticated(user): Authenticated<User>, customer: Customer) -> laravel::Result<Page> {
    user.reach(customer.company_id).authorize()?;

    Ok(inertia::render("Customers/Form", props! { customer }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut customer: Customer,
    Valid(input): Valid<CustomerForm>,
) -> laravel::Result<Redirect> {
    user.reach(customer.company_id).authorize()?;

    update!(customer { ..input }).await?;

    inertia::flash("success", "Cliente atualizado.")?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, customer: Customer) -> laravel::Result<Redirect> {
    user.reach(customer.company_id).authorize()?;

    customer.delete().await?;

    inertia::flash("success", "Cliente excluído.")?;

    Ok(redirect!(index))
}
