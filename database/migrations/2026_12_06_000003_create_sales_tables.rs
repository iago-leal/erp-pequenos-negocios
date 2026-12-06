use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sales", |table| {
            table.id();
            table.foreign_id("customer_id").nullable().constrained().null_on_delete();
            table.string("status").length(20).default("completed");
            table.date("sold_on");
            table.decimal("subtotal", 12, 2);
            table.decimal("discount", 12, 2).default(0);
            table.decimal("total", 12, 2);
            table.string("payment_method").length(20);
            table.text("notes").nullable();
            table.timestamps();

            table.index(["sold_on"]);
        })
        .await?;

    tx.schema()
        .create("sale_items", |table| {
            table.id();
            table.foreign_id("sale_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").constrained().restrict_on_delete();
            table.decimal("quantity", 12, 3);
            table.decimal("unit_price", 12, 2);
            table.decimal("total", 12, 2);
            table.timestamps();
        })
        .await
}
