use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for name in ["customers", "suppliers"] {
        tx.schema()
            .create(name, |table| {
                table.id();
                table.string("name");
                table.string("document").length(18).nullable();
                table.string("email").nullable();
                table.string("phone").length(20).nullable();
                table.string("address").nullable();
                table.text("notes").nullable();
                table.timestamps();

                table.index(["name"]);
            })
            .await?;
    }

    Ok(())
}
