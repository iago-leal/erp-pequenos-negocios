use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::team_members;
use crate::models::{User, UserPolicy};

#[laravel::input]
#[validate(authorize(UserPolicy::reset_password, route("user")))]
pub struct MemberPasswordForm {
    #[validate(
        required.message("Informe a nova senha."),
        password.message("A senha precisa ter pelo menos 8 caracteres."),
        confirmed.message("A confirmação não confere com a senha.")
    )]
    pub password: Password,
}

pub async fn edit(owner: Authenticated<User>, member: User) -> laravel::Result<Page> {
    owner.authorize(UserPolicy::reset_password, &member).await?;

    Ok(inertia::render("Team/Password", props! { member }))
}

// Storing a new hash signs the member out of every open session, so whoever
// knew the old password loses access at once.
pub async fn update(mut member: User, Valid(form): Valid<MemberPasswordForm>) -> laravel::Result<Redirect> {
    update!(member {
        password: form.password
    })
    .await?;

    inertia::flash(
        "success",
        format!(
            "Senha de {} redefinida. Informe a nova senha a essa pessoa.",
            member.name
        ),
    )?;

    Ok(redirect!(team_members::index))
}
