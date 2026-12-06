use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("financial_entries", |table| {
            table.id();
            table.string("kind").length(20);
            table.string("description");
            table.decimal("amount", 12, 2);
            table.date("due_on");
            table.date("paid_on").nullable();
            table.foreign_id("customer_id").nullable().constrained().null_on_delete();
            table.foreign_id("supplier_id").nullable().constrained().null_on_delete();
            table.foreign_id("sale_id").nullable().constrained().cascade_on_delete();
            table.text("notes").nullable();
            table.timestamps();

            table.index(["kind", "due_on"]);
        })
        .await
}
