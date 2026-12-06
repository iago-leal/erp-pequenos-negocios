use app::models::{Company, Customer, FinancialEntry, Product, Sale, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

async fn user_and_company() -> laravel::Result<(User, Company)> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;

    Ok((user, company))
}

#[laravel::test]
async fn lists_only_show_the_records_of_the_users_company(app: Application) -> laravel::Result<()> {
    let (user, company) = user_and_company().await?;
    let (_, other) = user_and_company().await?;

    create!(Customer {
        company: &company,
        name: "Cliente nosso"
    })
    .await?;
    create!(Customer {
        company: &other,
        name: "Cliente alheio"
    })
    .await?;
    Product::factory().count(2).recycle(&company).create().await?;
    Product::factory().count(3).recycle(&other).create().await?;
    FinancialEntry::factory().recycle(&other).create().await?;

    app.get("/clientes")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("customers.data", 1)
        .equals("customers.data.0.name", "Cliente nosso");

    app.get("/produtos")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("products.data", 2);

    app.get("/financeiro")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("entries.data", 0)
        .equals("summary.payable_open", "0");

    Ok(())
}

#[laravel::test]
async fn records_of_another_company_answer_as_missing(app: Application) -> laravel::Result<()> {
    let (user, _) = user_and_company().await?;
    let (_, other) = user_and_company().await?;

    let customer = Customer::factory().recycle(&other).create().await?;
    let product = Product::factory().recycle(&other).create().await?;
    let sale = Sale::factory().recycle(&other).create().await?;
    let entry = FinancialEntry::factory().recycle(&other).create().await?;

    for path in [
        format!("/clientes/{}/editar", customer.id),
        format!("/produtos/{}/editar", product.id),
        format!("/vendas/{}", sale.id),
        format!("/financeiro/{}/editar", entry.id),
    ] {
        app.get(path).acting_as(&user).await.assert_not_found();
    }

    app.put(format!("/clientes/{}", customer.id))
        .acting_as(&user)
        .form([("name", "Invadido")])
        .await
        .assert_not_found();

    app.delete(format!("/produtos/{}", product.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.post(format!("/vendas/{}/cancelamento", sale.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.post(format!("/financeiro/{}/pagamento", entry.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.assert_database_has("customers", json!({ "id": customer.id, "name": customer.name }))
        .await;
    app.assert_model_exists(&product).await;
    assert!(FinancialEntry::find_or_fail(entry.id).await?.paid_on.is_none());

    Ok(())
}

#[laravel::test]
async fn forms_refuse_records_of_another_company(app: Application) -> laravel::Result<()> {
    let (user, _) = user_and_company().await?;
    let (_, other) = user_and_company().await?;

    let customer = Customer::factory().recycle(&other).create().await?;
    let product = create!(Product::factory() { stock: Decimal::from(10) })
        .recycle(&other)
        .await?;

    app.post("/vendas")
        .acting_as(&user)
        .form([
            ("payment_method", "store_credit"),
            ("customer_id", customer.id.to_string().as_str()),
            ("items[0][product_id]", product.id.to_string().as_str()),
            ("items[0][quantity]", "1"),
            ("items[0][unit_price]", "10"),
        ])
        .await
        .assert_invalid(&["customer_id"]);

    app.post("/vendas")
        .acting_as(&user)
        .form([
            ("payment_method", "cash"),
            ("items[0][product_id]", product.id.to_string().as_str()),
            ("items[0][quantity]", "1"),
            ("items[0][unit_price]", "10"),
        ])
        .await
        .assert_invalid(&["items.0.product_id"]);

    app.post("/estoque")
        .acting_as(&user)
        .form([
            ("product_id", product.id.to_string().as_str()),
            ("kind", "exit"),
            ("quantity", "1"),
        ])
        .await
        .assert_invalid(&["product_id"]);

    app.post("/financeiro")
        .acting_as(&user)
        .form([
            ("kind", "receivable"),
            ("description", "Cobrança"),
            ("amount", "10"),
            ("due_on", "2030-01-05"),
            ("customer_id", customer.id.to_string().as_str()),
        ])
        .await
        .assert_invalid(&["customer_id"]);

    assert_eq!(Sale::query().count().await?, 0);
    assert_eq!(Product::find_or_fail(product.id).await?.stock, Decimal::from(10));

    Ok(())
}

#[laravel::test]
async fn two_companies_may_use_the_same_product_code(app: Application) -> laravel::Result<()> {
    let (user, _) = user_and_company().await?;
    let (_, other) = user_and_company().await?;

    create!(Product::factory() { sku: "CAF-500" }).recycle(&other).await?;

    app.post("/produtos")
        .acting_as(&user)
        .form([
            ("name", "Café"),
            ("sku", "CAF-500"),
            ("unit", "UN"),
            ("price", "10"),
            ("cost", "5"),
            ("min_stock", "0"),
        ])
        .await
        .assert_redirect_to("/produtos");

    assert_eq!(Product::query().filter(Product::sku.eq("CAF-500")).count().await?, 2);

    Ok(())
}
