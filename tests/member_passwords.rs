use app::models::{Company, User};
use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

fn new_password(password: &str) -> Vec<(&str, &str)> {
    vec![("password", password), ("password_confirmation", password)]
}

#[laravel::test]
async fn the_owner_resets_a_members_password(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let company = Company::find_or_fail(owner.company_id).await?;
    let member = create!(User::factory().member().recycle(&company) { password: "esquecida1" }).await?;

    let login = app
        .post("/login")
        .form([("email", member.email.as_str()), ("password", "esquecida1")])
        .await;
    login.assert_authenticated_as(&member);
    app.get("/painel").with_cookies_from(&login).await.assert_ok();

    app.get(format!("/equipe/{}/senha", member.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Team/Password")
        .equals("member.id", member.id);

    app.put(format!("/equipe/{}/senha", member.id))
        .acting_as(&owner)
        .form(new_password("provisoria9"))
        .await
        .assert_redirect_to("/equipe");

    let member = User::find_or_fail(member.id).await?;
    assert!(hash::check("provisoria9", &member.password).await);

    app.get("/painel")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login");

    app.post("/login")
        .form([("email", member.email.as_str()), ("password", "provisoria9")])
        .await
        .assert_authenticated_as(&member);

    Ok(())
}

#[laravel::test]
async fn a_weak_or_unconfirmed_password_is_refused(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let company = Company::find_or_fail(owner.company_id).await?;
    let member = create!(User::factory().member().recycle(&company) { password: "esquecida1" }).await?;

    app.put(format!("/equipe/{}/senha", member.id))
        .acting_as(&owner)
        .form([("password", "curta"), ("password_confirmation", "outra")])
        .await
        .assert_invalid(&["password"]);

    let member = User::find_or_fail(member.id).await?;
    assert!(hash::check("esquecida1", &member.password).await);

    Ok(())
}

#[laravel::test]
async fn only_the_owner_resets_passwords_and_only_of_others_in_the_company(app: Application) -> laravel::Result<()> {
    let owner = create!(User::factory() { password: "dono12345" }).await?;
    let company = Company::find_or_fail(owner.company_id).await?;
    let member = create!(User::factory().member().recycle(&company) { password: "esquecida1" }).await?;
    let outsider = create!(User::factory() { password: "alheia123" }).await?;

    app.get(format!("/equipe/{}/senha", owner.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    app.put(format!("/equipe/{}/senha", owner.id))
        .acting_as(&member)
        .form(new_password("invadida1"))
        .await
        .assert_forbidden();

    app.put(format!("/equipe/{}/senha", owner.id))
        .acting_as(&owner)
        .form(new_password("semconfirmar1"))
        .await
        .assert_forbidden();

    app.put(format!("/equipe/{}/senha", outsider.id))
        .acting_as(&owner)
        .form(new_password("invadida1"))
        .await
        .assert_not_found();

    let owner = User::find_or_fail(owner.id).await?;
    let outsider = User::find_or_fail(outsider.id).await?;
    assert!(hash::check("dono12345", &owner.password).await);
    assert!(hash::check("alheia123", &outsider.password).await);

    Ok(())
}
