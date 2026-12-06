use app::models::{
    Company, Customer, EntryKind, FinancialEntry, MovementKind, Product, Sale, SaleStatus, StockMovement, User,
};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

fn sale_form(product: &Product, quantity: &str, payment_method: &str) -> Vec<(String, String)> {
    vec![
        ("payment_method".into(), payment_method.into()),
        ("discount".into(), "1.00".into()),
        ("items[0][product_id]".into(), product.id.to_string()),
        ("items[0][quantity]".into(), quantity.into()),
        ("items[0][unit_price]".into(), "10.00".into()),
    ]
}

#[laravel::test]
async fn a_sale_takes_stock_and_records_a_receivable(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;
    let product = create!(Product::factory() { stock: Decimal::from(10) })
        .recycle(&company)
        .await?;

    app.post("/vendas")
        .acting_as(&user)
        .form(sale_form(&product, "3", "pix"))
        .await
        .assert_redirect();

    let sale = Sale::query().first().await?.expect("sale");
    assert_eq!(sale.subtotal, Decimal::from(30));
    assert_eq!(sale.total, Decimal::from(29));
    assert_eq!(sale.items().count().await?, 1);

    assert_eq!(Product::find_or_fail(product.id).await?.stock, Decimal::from(7));

    let movement = StockMovement::first_where(StockMovement::sale_id.eq(sale.id))
        .await?
        .expect("movement");
    assert_eq!(movement.kind, MovementKind::Sale);
    assert_eq!(movement.quantity, Decimal::from(-3));

    let receivable = FinancialEntry::first_where(FinancialEntry::sale_id.eq(sale.id))
        .await?
        .expect("receivable");
    assert_eq!(receivable.kind, EntryKind::Receivable);
    assert_eq!(receivable.amount, Decimal::from(29));
    assert!(receivable.is_paid());

    Ok(())
}

#[laravel::test]
async fn a_sale_cannot_exceed_the_stock(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;
    let product = create!(Product::factory() { stock: Decimal::from(2) })
        .recycle(&company)
        .await?;

    app.post("/vendas")
        .acting_as(&user)
        .form(sale_form(&product, "5", "cash"))
        .await
        .assert_invalid(&["items.0.quantity"]);

    assert_eq!(Sale::query().count().await?, 0);
    assert_eq!(Product::find_or_fail(product.id).await?.stock, Decimal::from(2));

    Ok(())
}

#[laravel::test]
async fn a_sale_needs_items(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/vendas")
        .acting_as(&user)
        .form([("payment_method", "cash")])
        .await
        .assert_invalid(&["items"]);

    Ok(())
}

#[laravel::test]
async fn store_credit_sales_need_a_customer_and_stay_open(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;
    let customer = Customer::factory().recycle(&company).create().await?;
    let product = create!(Product::factory() { stock: Decimal::from(10) })
        .recycle(&company)
        .await?;

    app.post("/vendas")
        .acting_as(&user)
        .form(sale_form(&product, "1", "store_credit"))
        .await
        .assert_invalid(&["customer_id"]);

    let mut form = sale_form(&product, "1", "store_credit");
    form.push(("customer_id".into(), customer.id.to_string()));
    form.push(("due_on".into(), "2030-02-01".into()));

    app.post("/vendas").acting_as(&user).form(form).await.assert_redirect();

    let receivable = FinancialEntry::first_where(FinancialEntry::customer_id.eq(customer.id))
        .await?
        .expect("receivable");
    assert!(!receivable.is_paid());
    assert_eq!(receivable.due_on.to_string(), "2030-02-01");

    Ok(())
}

#[laravel::test]
async fn cancelling_a_sale_returns_the_stock_and_removes_the_receivable(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;
    let customer = Customer::factory().recycle(&company).create().await?;
    let product = create!(Product::factory() { stock: Decimal::from(10) })
        .recycle(&company)
        .await?;

    let mut form = sale_form(&product, "4", "store_credit");
    form.push(("customer_id".into(), customer.id.to_string()));
    app.post("/vendas").acting_as(&user).form(form).await.assert_redirect();

    let sale = Sale::query().first().await?.expect("sale");

    app.post(format!("/vendas/{}/cancelamento", sale.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/vendas/{}", sale.id));

    assert_eq!(Sale::find_or_fail(sale.id).await?.status, SaleStatus::Cancelled);
    assert_eq!(Product::find_or_fail(product.id).await?.stock, Decimal::from(10));
    assert_eq!(
        FinancialEntry::query()
            .filter(FinancialEntry::sale_id.eq(sale.id))
            .count()
            .await?,
        0
    );

    app.post(format!("/vendas/{}/cancelamento", sale.id))
        .acting_as(&user)
        .await
        .assert_invalid(&["sale"]);

    Ok(())
}

#[laravel::test]
async fn a_received_sale_cannot_be_cancelled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;
    let product = create!(Product::factory() { stock: Decimal::from(10) })
        .recycle(&company)
        .await?;

    app.post("/vendas")
        .acting_as(&user)
        .form(sale_form(&product, "1", "cash"))
        .await
        .assert_redirect();

    let sale = Sale::query().first().await?.expect("sale");

    app.post(format!("/vendas/{}/cancelamento", sale.id))
        .acting_as(&user)
        .await
        .assert_invalid(&["sale"]);

    assert_eq!(Sale::find_or_fail(sale.id).await?.status, SaleStatus::Completed);

    Ok(())
}

#[laravel::test]
async fn a_sale_page_shows_its_items(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;
    let product = create!(Product::factory() { name: "Café", stock: Decimal::from(10) })
        .recycle(&company)
        .await?;

    app.post("/vendas")
        .acting_as(&user)
        .form(sale_form(&product, "2", "pix"))
        .await
        .assert_redirect();

    let sale = Sale::query().first().await?.expect("sale");

    app.get(format!("/vendas/{}", sale.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Sales/Show")
        .equals("sale.items.0.product.name", "Café")
        .has_count("entries", 1);

    Ok(())
}
