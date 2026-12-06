use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::actions::companies;
use crate::http::handlers::sessions;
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

#[laravel::input]
#[validate(authorize(CompanyPolicy::delete))]
pub struct CloseCompanyForm {
    #[validate(required.message("Digite o nome da empresa para confirmar."))]
    pub company_name: String,
    #[validate(
        required.message("Informe a sua senha."),
        current_password.message("A senha está incorreta.")
    )]
    pub current_password: Password,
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

pub async fn destroy(
    auth: Auth<User>,
    inertia: Inertia,
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<CloseCompanyForm>,
) -> laravel::Result<Redirect> {
    let company = Company::find_or_fail(user.company_id).await?;

    if form.company_name.trim() != company.name.trim() {
        return Err(InvalidInput::new()
            .with("company_name", "O nome digitado não confere com o nome da empresa.")
            .into());
    }

    companies::close(company.id).await?;

    auth.logout().await?;
    inertia.clear_history();
    inertia::flash(
        "success",
        format!("A empresa {} e todos os seus dados foram excluídos.", company.name),
    )?;

    Ok(redirect!(sessions::create))
}
