use app::models::{Company, Customer, User};
use app::support;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

async fn owner_of(company: &Company) -> laravel::Result<User> {
    User::factory().recycle(company).create().await
}

async fn customers_of(company: &Company) -> laravel::Result<u64> {
    Customer::query()
        .filter(Customer::company_id.eq(company.id))
        .count()
        .await
}

#[laravel::test]
async fn a_new_company_starts_with_a_fourteen_day_trial(app: Application) -> laravel::Result<()> {
    app.post("/cadastro")
        .form([
            ("company_name", "Padaria Pão Quente"),
            ("name", "Ana Lima"),
            ("email", "ana@example.com"),
            ("password", "segredo123"),
            ("password_confirmation", "segredo123"),
        ])
        .await
        .assert_redirect_to("/painel");

    let user = User::first_where(User::email.eq("ana@example.com"))
        .await?
        .expect("user");
    let company = Company::find_or_fail(user.company_id).await?;

    assert_eq!(company.trial_ends_on, support::today()?.checked_add(14.days())?);
    assert_eq!(company.paid_until, None);

    app.get("/assinatura")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Billing/Show")
        .equals("price", "59.90")
        .equals("annual_price", "599.00")
        .equals("auth.subscription.status", "trial")
        .equals("auth.subscription.days_left", 14)
        .equals("auth.subscription.read_only", false);

    Ok(())
}

#[laravel::test]
async fn a_company_past_due_keeps_working_during_the_grace_period(app: Application) -> laravel::Result<()> {
    let company = Company::factory().expired(3).create().await?;
    let owner = owner_of(&company).await?;

    app.post("/clientes")
        .acting_as(&owner)
        .form([("name", "Maria da Silva")])
        .await
        .assert_redirect_to("/clientes");

    assert_eq!(customers_of(&company).await?, 1);

    app.get("/clientes")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("auth.subscription.status", "past_due");

    Ok(())
}

#[laravel::test]
async fn a_blocked_company_can_read_but_not_change_anything(app: Application) -> laravel::Result<()> {
    let company = Company::factory().expired(30).create().await?;
    let owner = owner_of(&company).await?;

    app.get("/clientes")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("auth.subscription.status", "blocked")
        .equals("auth.subscription.read_only", true);

    app.post("/clientes")
        .acting_as(&owner)
        .from("/clientes/novo")
        .form([("name", "Maria da Silva")])
        .await
        .assert_redirect_back();

    assert_eq!(customers_of(&company).await?, 0);

    app.get("/assinatura").acting_as(&owner).await.assert_ok();

    app.post("/logout")
        .acting_as(&owner)
        .await
        .assert_redirect()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn recording_a_payment_unblocks_the_company(app: Application) -> laravel::Result<()> {
    let company = Company::factory().expired(30).create().await?;
    let owner = owner_of(&company).await?;

    app.command(&format!("subscription:pay {} --months=2", company.id))
        .await
        .assert_successful()
        .assert_error_output_contains("Pagamento registrado");

    let company = Company::find_or_fail(company.id).await?;
    let today = support::today()?;

    assert_eq!(company.paid_until, Some(today.yesterday()?.checked_add(2.months())?));

    app.post("/clientes")
        .acting_as(&owner)
        .form([("name", "Maria da Silva")])
        .await
        .assert_redirect_to("/clientes");

    app.get("/clientes")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("auth.subscription.status", "active");

    Ok(())
}

#[laravel::test]
async fn a_payment_during_the_trial_starts_after_the_trial(app: Application) -> laravel::Result<()> {
    let company = Company::factory().create().await?;

    app.command(&format!("subscription:pay {}", company.id))
        .await
        .assert_successful();

    let paid = Company::find_or_fail(company.id).await?;

    assert_eq!(paid.paid_until, Some(company.trial_ends_on.checked_add(1.month())?));

    Ok(())
}

#[laravel::test]
async fn a_payment_needs_at_least_one_month(app: Application) -> laravel::Result<()> {
    let company = Company::factory().create().await?;

    app.command(&format!("subscription:pay {} --months=0", company.id))
        .await
        .assert_failed();

    assert_eq!(Company::find_or_fail(company.id).await?.paid_until, None);

    Ok(())
}

#[laravel::test]
async fn an_annual_payment_covers_twelve_months(app: Application) -> laravel::Result<()> {
    let company = Company::factory().expired(30).create().await?;

    app.command(&format!("subscription:pay {} --annual", company.id))
        .await
        .assert_successful();

    let paid = Company::find_or_fail(company.id).await?;

    assert_eq!(
        paid.paid_until,
        Some(support::today()?.yesterday()?.checked_add(12.months())?)
    );

    Ok(())
}
