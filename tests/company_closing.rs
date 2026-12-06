use app::models::{Company, Customer, FinancialEntry, Product, Sale, StockMovement, Supplier, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

async fn company_with_a_sale(app: &Application) -> laravel::Result<(User, Company)> {
    let owner = create!(User::factory() { password: "dono12345" }).await?;
    let company = Company::find_or_fail(owner.company_id).await?;
    User::factory().member().recycle(&company).create().await?;
    Customer::factory().recycle(&company).create().await?;
    Supplier::factory().recycle(&company).create().await?;
    let product = create!(Product::factory() { stock: Decimal::from(10) })
        .recycle(&company)
        .await?;

    app.post("/vendas")
        .acting_as(&owner)
        .form([
            ("payment_method", "pix".to_string()),
            ("discount", "0".to_string()),
            ("items[0][product_id]", product.id.to_string()),
            ("items[0][quantity]", "2".to_string()),
            ("items[0][unit_price]", "10.00".to_string()),
        ])
        .await
        .assert_redirect();

    assert_eq!(Sale::query().filter(Sale::company_id.eq(company.id)).count().await?, 1);

    Ok((owner, company))
}

async fn rows_of(company_id: u64) -> laravel::Result<u64> {
    Ok(User::query().filter(User::company_id.eq(company_id)).count().await?
        + Customer::query()
            .filter(Customer::company_id.eq(company_id))
            .count()
            .await?
        + Supplier::query()
            .filter(Supplier::company_id.eq(company_id))
            .count()
            .await?
        + Product::query()
            .filter(Product::company_id.eq(company_id))
            .count()
            .await?
        + StockMovement::query()
            .filter(StockMovement::company_id.eq(company_id))
            .count()
            .await?
        + Sale::query().filter(Sale::company_id.eq(company_id)).count().await?
        + FinancialEntry::query()
            .filter(FinancialEntry::company_id.eq(company_id))
            .count()
            .await?)
}

#[laravel::test]
async fn the_owner_deletes_the_company_with_all_its_data(app: Application) -> laravel::Result<()> {
    let (owner, company) = company_with_a_sale(&app).await?;
    let (_, other) = company_with_a_sale(&app).await?;
    let other_rows = rows_of(other.id).await?;

    let session = app
        .post("/login")
        .form([("email", owner.email.as_str()), ("password", "dono12345")])
        .await;

    app.delete("/empresa")
        .with_cookies_from(&session)
        .form([
            ("company_name", company.name.as_str()),
            ("current_password", "dono12345"),
        ])
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    app.assert_model_missing(&company).await;
    assert_eq!(rows_of(company.id).await?, 0);
    assert_eq!(rows_of(other.id).await?, other_rows);

    app.get("/painel")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/login");

    app.post("/login")
        .form([("email", owner.email.as_str()), ("password", "dono12345")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_wrong_name_or_password_keeps_the_company(app: Application) -> laravel::Result<()> {
    let (owner, company) = company_with_a_sale(&app).await?;
    let rows = rows_of(company.id).await?;

    app.delete("/empresa")
        .acting_as(&owner)
        .form([("company_name", "Outra empresa"), ("current_password", "dono12345")])
        .await
        .assert_invalid_messages(&[("company_name", "O nome digitado não confere com o nome da empresa.")]);

    app.delete("/empresa")
        .acting_as(&owner)
        .form([
            ("company_name", company.name.as_str()),
            ("current_password", "errada123"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    app.assert_model_exists(&company).await;
    assert_eq!(rows_of(company.id).await?, rows);

    Ok(())
}

#[laravel::test]
async fn members_cannot_delete_the_company(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let company = Company::find_or_fail(owner.company_id).await?;
    let member = create!(User::factory().member().recycle(&company) { password: "membro123" }).await?;

    app.delete("/empresa")
        .acting_as(&member)
        .form([
            ("company_name", company.name.as_str()),
            ("current_password", "membro123"),
        ])
        .await
        .assert_forbidden();

    app.assert_model_exists(&company).await;
    app.assert_model_exists(&owner).await;

    Ok(())
}
