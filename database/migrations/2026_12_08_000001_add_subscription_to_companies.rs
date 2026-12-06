use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("companies", |table| {
            table.date("trial_ends_on").nullable();
            table.date("paid_until").nullable();
        })
        .await?;

    // Companies created before billing existed get the same trial a new one gets.
    for statement in [
        "UPDATE companies SET trial_ends_on = CURRENT_DATE + 14",
        "ALTER TABLE companies ALTER COLUMN trial_ends_on SET NOT NULL",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
