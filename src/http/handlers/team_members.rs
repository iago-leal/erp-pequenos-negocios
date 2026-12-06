use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Role, User, UserPolicy};

#[laravel::input]
#[validate(authorize(UserPolicy::manage_team))]
pub struct MemberForm {
    #[validate(
        required.message("Informe o nome."),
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
    #[validate(invalid = "Escolha o perfil de acesso.")]
    pub role: Role,
    #[validate(
        required.message("Informe a senha."),
        password.message("A senha precisa ter pelo menos 8 caracteres."),
        confirmed.message("A confirmação não confere com a senha.")
    )]
    pub password: Password,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let members = User::query()
        .filter(User::company_id.eq(user.company_id))
        .order_by(User::name)
        .get()
        .await?;

    Ok(inertia::render("Team/Index", props! { members }))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(UserPolicy::manage_team, ()).await?;

    Ok(inertia::render("Team/Create", props! {}))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<MemberForm>,
) -> laravel::Result<Redirect> {
    create!(User {
        company_id: user.company_id,
        name: form.name,
        email: form.email,
        role: form.role,
        password: form.password,
    })
    .await?;

    inertia::flash("success", "Pessoa adicionada à equipe.")?;

    Ok(redirect!(index))
}

pub async fn destroy(owner: Authenticated<User>, member: User) -> laravel::Result<Redirect> {
    owner.authorize(UserPolicy::delete, &member).await?;

    member.delete().await?;

    inertia::flash("success", "Pessoa removida da equipe.")?;

    Ok(redirect!(index))
}
