use app::models::{Company, EntryKind, FinancialEntry, Product, Supplier, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_entry_adds_stock_updates_the_cost_and_can_create_a_payable(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;
    let supplier = Supplier::factory().recycle(&company).create().await?;
    let product = create!(Product::factory() { stock: Decimal::from(10) })
        .recycle(&company)
        .await?;

    app.post("/estoque")
        .acting_as(&user)
        .form([
            ("product_id", product.id.to_string().as_str()),
            ("kind", "entry"),
            ("quantity", "5"),
            ("supplier_id", supplier.id.to_string().as_str()),
            ("unit_cost", "3.50"),
            ("payable_due_on", "2030-01-10"),
        ])
        .await
        .assert_redirect_to("/estoque");

    let product = Product::find_or_fail(product.id).await?;
    assert_eq!(product.stock, Decimal::from(15));
    assert_eq!(product.cost, "3.50".parse::<Decimal>()?);

    let payable = FinancialEntry::first_where(FinancialEntry::supplier_id.eq(supplier.id))
        .await?
        .expect("payable");
    assert_eq!(payable.kind, EntryKind::Payable);
    assert_eq!(payable.amount, "17.50".parse::<Decimal>()?);

    Ok(())
}

#[laravel::test]
async fn an_exit_cannot_take_more_than_the_stock(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;
    let product = create!(Product::factory() { stock: Decimal::from(3) })
        .recycle(&company)
        .await?;

    app.post("/estoque")
        .acting_as(&user)
        .form([
            ("product_id", product.id.to_string().as_str()),
            ("kind", "exit"),
            ("quantity", "4"),
        ])
        .await
        .assert_invalid(&["quantity"]);

    assert_eq!(Product::find_or_fail(product.id).await?.stock, Decimal::from(3));

    Ok(())
}

#[laravel::test]
async fn an_adjustment_sets_the_counted_stock(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;
    let product = create!(Product::factory() { stock: Decimal::from(12) })
        .recycle(&company)
        .await?;

    app.post("/estoque")
        .acting_as(&user)
        .form([
            ("product_id", product.id.to_string().as_str()),
            ("kind", "adjustment"),
            ("quantity", "9"),
        ])
        .await
        .assert_redirect_to("/estoque");

    assert_eq!(Product::find_or_fail(product.id).await?.stock, Decimal::from(9));
    app.assert_database_has(
        "stock_movements",
        json!({ "product_id": product.id, "kind": "adjustment" }),
    )
    .await;

    Ok(())
}
