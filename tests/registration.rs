use app::models::{Company, Role, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_business_can_sign_up_and_becomes_the_owner(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/cadastro")
        .form([
            ("company_name", "Padaria Pão Quente"),
            ("name", "Ana Lima"),
            ("email", "Ana@Example.com"),
            ("password", "segredo123"),
            ("password_confirmation", "segredo123"),
        ])
        .await;

    let user = User::first_where(User::email.eq("ana@example.com"))
        .await?
        .expect("user");

    response.assert_redirect_to("/painel").assert_authenticated_as(&user);

    assert_eq!(user.role, Role::Owner);
    assert_eq!(Company::find_or_fail(user.company_id).await?.name, "Padaria Pão Quente");

    Ok(())
}

#[laravel::test]
async fn sign_up_checks_the_email_and_password(app: Application) -> laravel::Result<()> {
    let existing = User::factory().create().await?;

    app.post("/cadastro")
        .form([
            ("company_name", "Outra"),
            ("name", "Bruno"),
            ("email", existing.email.as_str()),
            ("password", "segredo123"),
            ("password_confirmation", "diferente"),
        ])
        .await
        .assert_invalid(&["email", "password"])
        .assert_guest();

    assert_eq!(Company::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_sign_up_page_is_for_guests(app: Application) -> laravel::Result<()> {
    app.get("/cadastro").await.assert_inertia().component("Auth/Register");

    let user = User::factory().create().await?;
    app.get("/cadastro")
        .acting_as(&user)
        .await
        .assert_redirect_to("/painel");

    Ok(())
}
