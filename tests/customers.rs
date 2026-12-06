use app::models::{Company, Customer, Supplier, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn customers_are_listed_and_searchable(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;
    laravel::model::create!(Customer {
        company: &company,
        name: "Maria da Silva"
    })
    .await?;
    laravel::model::create!(Customer {
        company: &company,
        name: "João Souza"
    })
    .await?;

    app.get("/clientes?search=Maria")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Customers/Index")
        .has_count("customers.data", 1)
        .equals("customers.data.0.name", "Maria da Silva");

    Ok(())
}

#[laravel::test]
async fn a_customer_can_be_created(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/clientes")
        .acting_as(&user)
        .form([
            ("name", "Maria da Silva"),
            ("document", "123.456.789-00"),
            ("email", "maria@example.com"),
            ("phone", "(11) 98888-7777"),
        ])
        .await
        .assert_redirect_to("/clientes");

    app.assert_database_has(
        "customers",
        json!({ "name": "Maria da Silva", "document": "123.456.789-00" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_customer_needs_a_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/clientes")
        .acting_as(&user)
        .form([("name", ""), ("email", "not-an-email")])
        .await
        .assert_invalid(&["name", "email"])
        .assert_invalid_messages(&[("name", "Informe o nome.")]);

    app.assert_database_count("customers", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_customer_can_be_updated_and_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;
    let customer = Customer::factory().recycle(&company).create().await?;

    app.put(format!("/clientes/{}", customer.id))
        .acting_as(&user)
        .form([("name", "Novo Nome")])
        .await
        .assert_redirect_to("/clientes");

    app.assert_database_has("customers", json!({ "id": customer.id, "name": "Novo Nome" }))
        .await;

    app.delete(format!("/clientes/{}", customer.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/clientes");

    app.assert_database_missing("customers", json!({ "id": customer.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_supplier_can_be_created(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/fornecedores")
        .acting_as(&user)
        .form([("name", "Distribuidora Central"), ("document", "12.345.678/0001-90")])
        .await
        .assert_redirect_to("/fornecedores");

    assert_eq!(Supplier::query().count().await?, 1);

    Ok(())
}
