use app::models::{Company, FinancialEntry, Product, Sale, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_entry_can_be_created(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/financeiro")
        .acting_as(&user)
        .form([
            ("kind", "payable"),
            ("description", "Aluguel"),
            ("amount", "1500.00"),
            ("due_on", "2030-01-05"),
        ])
        .await
        .assert_redirect_to("/financeiro");

    app.assert_database_has(
        "financial_entries",
        json!({ "description": "Aluguel", "kind": "payable" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_entry_needs_a_positive_amount(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/financeiro")
        .acting_as(&user)
        .form([
            ("kind", "payable"),
            ("description", "Aluguel"),
            ("amount", "0"),
            ("due_on", "2030-01-05"),
        ])
        .await
        .assert_invalid(&["amount"]);

    Ok(())
}

#[laravel::test]
async fn an_entry_can_be_paid_and_the_payment_reversed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;
    let entry = FinancialEntry::factory().recycle(&company).create().await?;

    app.post(format!("/financeiro/{}/pagamento", entry.id))
        .acting_as(&user)
        .form([("paid_on", "2030-01-04")])
        .await
        .assert_redirect();

    let paid = FinancialEntry::find_or_fail(entry.id).await?;
    assert_eq!(paid.paid_on.map(|date| date.to_string()).as_deref(), Some("2030-01-04"));

    app.delete(format!("/financeiro/{}/pagamento", entry.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    assert!(FinancialEntry::find_or_fail(entry.id).await?.paid_on.is_none());

    Ok(())
}

#[laravel::test]
async fn entries_from_sales_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;
    let product = create!(Product::factory() { stock: Decimal::from(5) })
        .recycle(&company)
        .await?;

    app.post("/vendas")
        .acting_as(&user)
        .form([
            ("payment_method", "pix"),
            ("items[0][product_id]", product.id.to_string().as_str()),
            ("items[0][quantity]", "1"),
            ("items[0][unit_price]", "10"),
        ])
        .await
        .assert_redirect();

    let sale = Sale::query().first().await?.expect("sale");
    let entry = FinancialEntry::first_where(FinancialEntry::sale_id.eq(sale.id))
        .await?
        .expect("entry");

    app.delete(format!("/financeiro/{}", entry.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    app.assert_model_exists(&entry).await;

    Ok(())
}

#[laravel::test]
async fn the_index_summarises_open_and_paid_entries(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;
    create!(FinancialEntry::factory().receivable() { amount: Decimal::from(100) })
        .recycle(&company)
        .await?;
    create!(FinancialEntry::factory() { amount: Decimal::from(40) })
        .recycle(&company)
        .await?;
    create!(FinancialEntry::factory().paid() { amount: Decimal::from(25) })
        .recycle(&company)
        .await?;

    app.get("/financeiro")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("FinancialEntries/Index")
        .has_count("entries.data", 3)
        .equals("summary.receivable_open", "100.00")
        .equals("summary.payable_open", "40.00")
        .equals("summary.paid_this_month", "25.00");

    Ok(())
}
