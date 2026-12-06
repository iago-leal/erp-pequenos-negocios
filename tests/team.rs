use app::models::{Company, Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;

fn member_form(email: &str) -> Vec<(&str, &str)> {
    vec![
        ("name", "Carla Souza"),
        ("email", email),
        ("role", "member"),
        ("password", "segredo123"),
        ("password_confirmation", "segredo123"),
    ]
}

#[laravel::test]
async fn the_owner_adds_people_to_the_company(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    app.post("/equipe")
        .acting_as(&owner)
        .form(member_form("carla@example.com"))
        .await
        .assert_redirect_to("/equipe");

    let member = User::first_where(User::email.eq("carla@example.com"))
        .await?
        .expect("member");
    assert_eq!(member.company_id, owner.company_id);
    assert_eq!(member.role, Role::Member);

    app.get("/equipe")
        .acting_as(&member)
        .await
        .assert_inertia()
        .component("Team/Index")
        .has_count("members", 2);

    Ok(())
}

#[laravel::test]
async fn members_cannot_manage_the_team_or_the_company(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let company = Company::find_or_fail(owner.company_id).await?;
    let member = User::factory().member().recycle(&company).create().await?;

    app.get("/equipe/nova-pessoa")
        .acting_as(&member)
        .await
        .assert_forbidden();

    app.post("/equipe")
        .acting_as(&member)
        .form(member_form("intruso@example.com"))
        .await
        .assert_forbidden();

    app.delete(format!("/equipe/{}", owner.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    app.put("/empresa")
        .acting_as(&member)
        .form([("name", "Novo nome")])
        .await
        .assert_forbidden();

    app.assert_model_exists(&owner).await;
    assert_eq!(Company::find_or_fail(company.id).await?.name, company.name);

    Ok(())
}

#[laravel::test]
async fn the_owner_removes_members_but_not_themselves_nor_outsiders(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let company = Company::find_or_fail(owner.company_id).await?;
    let member = User::factory().member().recycle(&company).create().await?;
    let outsider = User::factory().create().await?;

    app.delete(format!("/equipe/{}", member.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/equipe");
    app.assert_model_missing(&member).await;

    app.delete(format!("/equipe/{}", owner.id))
        .acting_as(&owner)
        .await
        .assert_forbidden();

    app.delete(format!("/equipe/{}", outsider.id))
        .acting_as(&owner)
        .await
        .assert_not_found();

    app.assert_model_exists(&owner).await;
    app.assert_model_exists(&outsider).await;

    Ok(())
}

#[laravel::test]
async fn the_owner_updates_the_company(app: Application) -> laravel::Result<()> {
    let owner = create!(User::factory() { name: "Dona" }).await?;

    app.put("/empresa")
        .acting_as(&owner)
        .form([("name", "Mercado Bom Preço"), ("document", "12.345.678/0001-90")])
        .await
        .assert_redirect_to("/empresa");

    let company = Company::find_or_fail(owner.company_id).await?;
    assert_eq!(company.name, "Mercado Bom Preço");
    assert_eq!(company.document.as_deref(), Some("12.345.678/0001-90"));

    app.get("/painel")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("auth.company.name", "Mercado Bom Preço");

    Ok(())
}
