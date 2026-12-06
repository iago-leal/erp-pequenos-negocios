use laravel::auth::Auth;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::actions::subscriptions;
use crate::http::handlers::dashboard;
use crate::models::{Company, Role, User};

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(
        required.message("Informe o nome da empresa."),
        max_length(255).message("Use no máximo :max caracteres.")
    )]
    pub company_name: String,
    #[validate(
        required.message("Informe seu nome."),
        max_length(255).message("Use no máximo :max caracteres.")
    )]
    pub name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("Informe o e-mail."),
        email.message("Informe um e-mail válido."),
        max_length(255).message("Use no máximo :max caracteres."),
        unique(User::email).message("Este e-mail já está cadastrado.")
    )]
    pub email: String,
    #[validate(
        required.message("Informe a senha."),
        password.message("A senha precisa ter pelo menos 8 caracteres."),
        confirmed.message("A confirmação não confere com a senha.")
    )]
    pub password: Password,
}

pub async fn create() -> Page {
    inertia::render("Auth/Register", props! {})
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Registration>) -> laravel::Result<Redirect> {
    let user = db::transaction(async |_| {
        let company = create!(Company {
            name: &form.company_name,
            trial_ends_on: subscriptions::trial_end()?,
        })
        .await?;

        create!(User {
            company: &company,
            name: &form.name,
            email: &form.email,
            password: &form.password,
            role: Role::Owner,
        })
        .await
    })
    .await?;

    auth.login(&user).await?;

    inertia::flash("success", "Empresa cadastrada. Bem-vindo!")?;

    Ok(redirect!(dashboard::show))
}
