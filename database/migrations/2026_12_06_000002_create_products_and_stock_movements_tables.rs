use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("name");
            table.string("sku").length(50).nullable().unique();
            table.string("unit").length(10).default("UN");
            table.decimal("price", 12, 2);
            table.decimal("cost", 12, 2).default(0);
            table.decimal("stock", 12, 3).default(0);
            table.decimal("min_stock", 12, 3).default(0);
            table.boolean("active").default(true);
            table.timestamps();

            table.index(["name"]);
        })
        .await?;

    tx.schema()
        .create("stock_movements", |table| {
            table.id();
            table.foreign_id("product_id").constrained().restrict_on_delete();
            table.foreign_id("supplier_id").nullable().constrained().null_on_delete();
            table.big_integer("sale_id").nullable().index();
            table.string("kind").length(20);
            table.decimal("quantity", 12, 3);
            table.decimal("unit_cost", 12, 2).nullable();
            table.string("notes").nullable();
            table.timestamps();

            table.index(["product_id", "created_at"]);
        })
        .await
}
