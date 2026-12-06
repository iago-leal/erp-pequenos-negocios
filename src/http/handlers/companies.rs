use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Company, CompanyPolicy, User};

#[laravel::input(fills = Company)]
#[validate(authorize(CompanyPolicy::update))]
pub struct CompanyForm {
    #[validate(
        required.message("Informe o nome da empresa."),
        max_length(255).message("Use no máximo :max caracteres.")
    )]
    pub name: String,
    #[validate(max_length(18).message("Use no máximo :max caracteres."))]
    pub document: Option<String>,
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let company = Company::find_or_fail(user.company_id).await?;
    let can_update = user.is_owner();

    Ok(inertia::render("Company/Edit", props! { company, can_update }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CompanyForm>,
) -> laravel::Result<Redirect> {
    let mut company = Company::find_or_fail(user.company_id).await?;

    update!(company { ..input }).await?;

    inertia::flash("success", "Dados da empresa atualizados.")?;

    Ok(redirect!(edit))
}
