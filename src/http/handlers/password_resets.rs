use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, ValidRequest};

use crate::http::handlers::sessions;
use crate::mail::ResetPasswordLink;
use crate::models::User;

const LINK_MINUTES: u64 = 60;

#[laravel::input]
#[validate(anyone)]
pub struct ResetLinkRequest {
    #[transform(lowercase)]
    #[validate(required.message("Informe o e-mail."), email.message("Informe um e-mail válido."))]
    pub email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct NewPassword {
    #[validate(required)]
    pub token: String,
    #[transform(lowercase)]
    #[validate(required.message("Informe o e-mail."), email.message("Informe um e-mail válido."))]
    pub email: String,
    #[validate(
        required.message("Informe a nova senha."),
        password.message("A senha precisa ter pelo menos 8 caracteres."),
        confirmed.message("A confirmação não confere com a senha.")
    )]
    pub password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    pub email: String,
}

pub async fn create() -> Page {
    inertia::render("Auth/ForgotPassword", props! {})
}

// The answer is the same whether or not the e-mail has an account, so the form
// can't be used to find out who uses the system.
pub async fn store(passwords: Passwords<User>, request: ValidRequest<ResetLinkRequest>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("password-reset:{}", request.request().ip());

    rate_limit::check(&key, limit).await??;
    rate_limit::hit(&key, limit).await?;

    let email = request.email.clone();

    passwords
        .send_reset_link_with(&email, async |user, token| {
            let url = route!(edit, token = &token, email = &email)?;
            let link = ResetPasswordLink {
                name: user.name.clone(),
                url,
                minutes: LINK_MINUTES,
            };

            mail::to(&user).queue(link).await
        })
        .await?;

    inertia::flash(
        "success",
        "Se esse e-mail tiver cadastro, enviamos para ele um link para redefinir a senha. Confira também a caixa de spam.",
    )?;

    Ok(redirect!(create))
}

#[laravel::auth::page(reset_password)]
pub async fn edit(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> laravel::Result<Page> {
    let valid = passwords.validate(&email, &token).await?.is_some();

    Ok(inertia::render("Auth/ResetPassword", props! { token, email, valid }))
}

pub async fn update(passwords: Passwords<User>, Valid(form): Valid<NewPassword>) -> laravel::Result<Redirect> {
    if passwords.validate(&form.email, &form.token).await?.is_none() {
        return Err(InvalidInput::new()
            .with("email", "Este link de redefinição é inválido ou expirou. Peça um novo.")
            .into());
    }

    passwords.reset(&form.email, &form.token, &form.password).await?;

    inertia::flash("success", "Senha redefinida. Entre com a nova senha.")?;

    Ok(redirect!(sessions::create))
}
