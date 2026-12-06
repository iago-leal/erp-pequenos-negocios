use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct PasswordForm {
    #[validate(
        required.message("Informe a senha atual."),
        current_password.message("A senha atual está incorreta.")
    )]
    pub current_password: Password,
    #[validate(
        required.message("Informe a nova senha."),
        password.message("A senha precisa ter pelo menos 8 caracteres."),
        confirmed.message("A confirmação não confere com a senha.")
    )]
    pub password: Password,
}

pub async fn edit() -> Page {
    inertia::render("Profile/Password", props! {})
}

pub async fn update(auth: Auth<User>, Valid(form): Valid<PasswordForm>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    inertia::flash(
        "success",
        "Senha alterada. As outras sessões abertas com sua conta foram encerradas.",
    )?;

    Ok(redirect!(edit))
}
