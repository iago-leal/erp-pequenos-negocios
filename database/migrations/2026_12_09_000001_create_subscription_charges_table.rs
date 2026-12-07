use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subscription_charges", |table| {
            table.id();
            table.foreign_id("company_id").constrained().cascade_on_delete();
            table.string("plan").length(20);
            table.string("method").length(20);
            table.string("status").length(20);
            table.integer("amount_cents");
            table.integer("months");
            table.big_integer("appmax_order_id").nullable();
            table.text("pix_emv").nullable();
            table.text("pix_qrcode").nullable();
            table.text("boleto_url").nullable();
            table.string("boleto_line").nullable();
            table.timestamp("paid_at").nullable();
            table.timestamps();

            table.index(["company_id", "created_at"]);
            table.index(["appmax_order_id"]);
            table.index(["status"]);
        })
        .await?;

    tx.schema()
        .alter("companies", |table| {
            table.big_integer("appmax_customer_id").nullable();
            table.string("auto_renew_plan").length(20).nullable();
            table.string("card_token").nullable();
            table.string("card_last_digits").length(4).nullable();
        })
        .await
}
