use app::models::User;
use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_change_their_password_with_the_current_one(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "provisoria1" }).await?;

    app.put("/perfil/senha")
        .acting_as(&user)
        .form([
            ("current_password", "provisoria1"),
            ("password", "minhasenha9"),
            ("password_confirmation", "minhasenha9"),
        ])
        .await
        .assert_redirect_to("/perfil/senha")
        .assert_authenticated_as(&user);

    let user = User::find_or_fail(user.id).await?;
    assert!(hash::check("minhasenha9", &user.password).await);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "minhasenha9")])
        .await
        .assert_redirect_to("/painel");

    Ok(())
}

#[laravel::test]
async fn a_wrong_current_password_or_a_weak_new_one_is_refused(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "provisoria1" }).await?;

    app.put("/perfil/senha")
        .acting_as(&user)
        .form([
            ("current_password", "errada"),
            ("password", "curta"),
            ("password_confirmation", "outra"),
        ])
        .await
        .assert_invalid(&["current_password", "password"])
        .assert_invalid_messages(&[("current_password", "A senha atual está incorreta.")]);

    let user = User::find_or_fail(user.id).await?;
    assert!(hash::check("provisoria1", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn the_password_page_needs_a_login(app: Application) -> laravel::Result<()> {
    app.get("/perfil/senha").await.assert_redirect_to("/login");

    let user = User::factory().create().await?;

    app.get("/perfil/senha")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Profile/Password");

    Ok(())
}
