use app::actions::stock::{self, Movement};
use app::models::{Company, MovementKind, Product, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_product_can_be_created(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/produtos")
        .acting_as(&user)
        .form([
            ("name", "Café torrado"),
            ("sku", "CAF-500"),
            ("unit", "UN"),
            ("price", "24.90"),
            ("cost", "15.00"),
            ("min_stock", "10"),
            ("active", "1"),
        ])
        .await
        .assert_redirect_to("/produtos");

    let product = Product::first_where(Product::sku.eq("CAF-500"))
        .await?
        .expect("product");
    assert_eq!(product.price, "24.90".parse::<Decimal>()?);
    assert_eq!(product.stock, Decimal::from(0));

    Ok(())
}

#[laravel::test]
async fn the_sku_must_be_unique_but_ignores_the_product_itself(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;
    let product = create!(Product::factory() { sku: "ABC" }).recycle(&company).await?;
    create!(Product::factory() { sku: "XYZ" }).recycle(&company).await?;

    let form = |sku: &'static str| {
        [
            ("name", "Produto"),
            ("sku", sku),
            ("unit", "UN"),
            ("price", "10"),
            ("cost", "5"),
            ("min_stock", "0"),
        ]
    };

    app.put(format!("/produtos/{}", product.id))
        .acting_as(&user)
        .form(form("XYZ"))
        .await
        .assert_invalid(&["sku"]);

    app.put(format!("/produtos/{}", product.id))
        .acting_as(&user)
        .form(form("ABC"))
        .await
        .assert_valid(&["sku"])
        .assert_redirect_to("/produtos");

    Ok(())
}

#[laravel::test]
async fn products_with_history_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;
    let product = Product::factory().recycle(&company).create().await?;

    stock::record(Movement::new(
        company.id,
        product.id,
        MovementKind::Entry,
        Decimal::from(5),
    ))
    .await?;

    app.delete(format!("/produtos/{}", product.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    app.assert_model_exists(&product).await;

    Ok(())
}

#[laravel::test]
async fn the_low_stock_filter_lists_only_products_below_the_minimum(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let company = Company::find_or_fail(user.company_id).await?;
    create!(Product::factory() { name: "Acabando", stock: Decimal::from(2), min_stock: Decimal::from(5) })
        .recycle(&company)
        .await?;
    create!(Product::factory() { name: "Sobrando", stock: Decimal::from(50), min_stock: Decimal::from(5) })
        .recycle(&company)
        .await?;

    app.get("/produtos?low_stock=true")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Products/Index")
        .has_count("products.data", 1)
        .equals("products.data.0.name", "Acabando");

    Ok(())
}
