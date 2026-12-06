use laravel::db::{self, AnyTransaction};

const TENANT_TABLES: [&str; 6] = [
    "customers",
    "suppliers",
    "products",
    "stock_movements",
    "sales",
    "financial_entries",
];

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("companies", |table| {
            table.id();
            table.string("name");
            table.string("document").length(18).nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("users", |table| {
            table.foreign_id("company_id").nullable().constrained().cascade_on_delete();
            table.string("role").length(20).default("owner");
        })
        .await?;

    for name in TENANT_TABLES {
        tx.schema()
            .alter(name, |table| {
                table.foreign_id("company_id").nullable().constrained().cascade_on_delete();
            })
            .await?;
    }

    assign_existing_rows_to_a_company().await?;

    for statement in [
        "ALTER TABLE users ALTER COLUMN company_id SET NOT NULL",
        "ALTER TABLE customers ALTER COLUMN company_id SET NOT NULL",
        "ALTER TABLE suppliers ALTER COLUMN company_id SET NOT NULL",
        "ALTER TABLE products ALTER COLUMN company_id SET NOT NULL",
        "ALTER TABLE stock_movements ALTER COLUMN company_id SET NOT NULL",
        "ALTER TABLE sales ALTER COLUMN company_id SET NOT NULL",
        "ALTER TABLE financial_entries ALTER COLUMN company_id SET NOT NULL",
    ] {
        tx.query(statement).statement().await?;
    }

    tx.schema()
        .alter("products", |table| {
            table.drop_unique(["sku"]);
            table.unique(["company_id", "sku"]);
            table.index(["company_id", "name"]);
        })
        .await?;

    tx.schema()
        .alter("sales", |table| {
            table.index(["company_id", "sold_on"]);
        })
        .await?;

    tx.schema()
        .alter("financial_entries", |table| {
            table.index(["company_id", "kind", "due_on"]);
        })
        .await
}

// Rows created before multi-tenancy all belonged to the single business that
// used the app, so they move into one company together.
async fn assign_existing_rows_to_a_company() -> laravel::Result<()> {
    let users = db::query!("SELECT COUNT(*) FROM users").scalar::<i64>().await?.unwrap_or(0);

    if users == 0 {
        return Ok(());
    }

    let company: i64 = db::query!(
        "INSERT INTO companies (name, created_at, updated_at) VALUES ('Minha empresa', now(), now()) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or_default();

    db::query!("UPDATE users SET company_id = {company}").update().await?;
    db::query!("UPDATE customers SET company_id = {company}").update().await?;
    db::query!("UPDATE suppliers SET company_id = {company}").update().await?;
    db::query!("UPDATE products SET company_id = {company}").update().await?;
    db::query!("UPDATE stock_movements SET company_id = {company}").update().await?;
    db::query!("UPDATE sales SET company_id = {company}").update().await?;
    db::query!("UPDATE financial_entries SET company_id = {company}").update().await?;

    Ok(())
}
