use app::models::{ChargeMethod, ChargeStatus, Company, Plan, SubscriptionCharge, User};
use app::support;
use laravel::http::Method;
use laravel::http::client::{self, HttpFake};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

const ORDER: i64 = 555;

/// A fake Appmax whose order reports `status` when read back.
fn appmax(status: &'static str) -> HttpFake {
    appmax_answering_card(status, json!({ "data": { "payment": { "pay_reference": "ref-1" } } }))
}

fn appmax_answering_card(status: &'static str, card: impl Into<client::FakeHandler>) -> HttpFake {
    client::fake()
        .with(
            "auth.appmax.test/oauth2/token",
            json!({ "access_token": "token-de-acesso", "expires_in": 3600 }),
        )
        .with(
            "api.appmax.test/v1/customers",
            json!({ "data": { "customer": { "id": 77 } } }),
        )
        .with(
            "api.appmax.test/v1/orders/*",
            json!({ "data": { "order": { "id": ORDER, "status": status } } }),
        )
        .with(
            "api.appmax.test/v1/orders",
            json!({ "data": { "order": { "id": ORDER } } }),
        )
        .with(
            "api.appmax.test/v1/payments/pix",
            json!({ "data": { "payment": { "pix_emv": "00020126pix", "pix_qrcode": "iVBORw0KGgo" } } }),
        )
        .with(
            "api.appmax.test/v1/payments/boleto",
            json!({ "data": { "payment": {
                "boleto_link_pdf": "https://boleto.appmax.test/555.pdf",
                "boleto_digitable_line": "34191.79001 01043.510047"
            } } }),
        )
        .with(
            "api.appmax.test/v1/payments/tokenize",
            json!({ "data": { "token": "cartao-tokenizado" } }),
        )
        .with("api.appmax.test/v1/payments/credit-card", card)
        .prevent_stray_requests()
}

fn card_payments(http: &HttpFake) -> usize {
    http.sent()
        .iter()
        .filter(|request| request.url().ends_with("/v1/payments/credit-card"))
        .count()
}

async fn owner_of(company: &Company) -> laravel::Result<User> {
    User::factory().recycle(company).create().await
}

const PAYER: [(&str, &str); 2] = [("document", "529.982.247-25"), ("phone", "(11) 91234-5678")];

fn card_form(plan: &'static str, auto_renew: &'static str) -> Vec<(&'static str, &'static str)> {
    let mut form = vec![
        ("plan", plan),
        ("method", "card"),
        ("card_number", "4000 0000 0000 0010"),
        ("card_holder", "ANA LIMA"),
        ("card_month", "12"),
        ("card_year", "2030"),
        ("card_cvv", "123"),
        ("auto_renew", auto_renew),
    ];
    form.extend(PAYER);
    form
}

async fn only_charge(company: &Company) -> laravel::Result<SubscriptionCharge> {
    SubscriptionCharge::first_where(SubscriptionCharge::company_id.eq(company.id))
        .await
        .map(|charge| charge.expect("charge"))
}

#[laravel::test]
async fn paying_with_pix_shows_the_code_until_appmax_confirms(app: Application) -> laravel::Result<()> {
    let http = appmax("pendente");
    let company = Company::factory().create().await?;
    let owner = owner_of(&company).await?;

    let mut form = vec![("plan", "monthly"), ("method", "pix")];
    form.extend(PAYER);

    let response = app.post("/assinatura/cobrancas").acting_as(&owner).form(form).await;
    let charge = only_charge(&company).await?;

    response.assert_redirect_to(format!("/assinatura/cobrancas/{}", charge.id));

    assert_eq!(charge.status, ChargeStatus::Pending);
    assert_eq!(charge.amount_cents, 5990);
    assert_eq!(charge.appmax_order_id, Some(ORDER));
    assert_eq!(charge.pix_emv.as_deref(), Some("00020126pix"));
    assert_eq!(Company::find_or_fail(company.id).await?.appmax_customer_id, Some(77));

    http.assert_sent(|request| {
        request.url() == "https://api.appmax.test/v1/customers"
            && request.data()["document_number"] == "52998224725"
            && request.data()["phone"] == "11912345678"
    });
    http.assert_sent(|request| {
        request.url() == "https://api.appmax.test/v1/orders"
            && request.has_header("authorization", "Bearer token-de-acesso")
            && request.data()["products_value"] == 5990
    });

    app.get(format!("/assinatura/cobrancas/{}", charge.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Billing/Charge")
        .equals("charge.status", "pending")
        .equals("charge.pix_emv", "00020126pix");

    assert_eq!(Company::find_or_fail(company.id).await?.paid_until, None);

    Ok(())
}

#[laravel::test]
async fn paying_with_boleto_gives_the_boleto_link(app: Application) -> laravel::Result<()> {
    let _http = appmax("pendente");
    let company = Company::factory().create().await?;
    let owner = owner_of(&company).await?;

    let mut form = vec![("plan", "annual"), ("method", "boleto")];
    form.extend(PAYER);

    app.post("/assinatura/cobrancas")
        .acting_as(&owner)
        .form(form)
        .await
        .assert_redirect();

    let charge = only_charge(&company).await?;

    assert_eq!(charge.amount_cents, 59900);
    assert_eq!(charge.months, 12);
    assert_eq!(charge.boleto_url.as_deref(), Some("https://boleto.appmax.test/555.pdf"));

    Ok(())
}

#[laravel::test]
async fn the_webhook_records_the_payment_once_appmax_confirms_it(app: Application) -> laravel::Result<()> {
    let company = Company::factory().create().await?;
    let charge = create!(SubscriptionCharge {
        company_id: company.id,
        plan: Plan::Monthly,
        method: ChargeMethod::Pix,
        status: ChargeStatus::Pending,
        amount_cents: 5990,
        months: 1,
        appmax_order_id: Some(ORDER),
    })
    .await?;
    let http = appmax("aprovado");
    let event = json!({ "event": "OrderPaidByPix", "data": { "id": ORDER, "customer_id": 77 } });

    for _ in 0..2 {
        app.post("/api/webhooks/appmax?token=token-do-webhook")
            .json(&event)
            .await
            .assert_ok();
    }

    let company = Company::find_or_fail(company.id).await?;
    let paid_until = company.trial_ends_on.checked_add(1.month())?;

    assert_eq!(company.paid_until, Some(paid_until));
    assert_eq!(
        SubscriptionCharge::find_or_fail(charge.id).await?.status,
        ChargeStatus::Paid
    );
    http.assert_sent(|request| {
        request.method() == Method::GET && request.url() == format!("https://api.appmax.test/v1/orders/{ORDER}")
    });

    Ok(())
}

#[laravel::test]
async fn the_webhook_ignores_calls_without_the_secret_token(app: Application) -> laravel::Result<()> {
    let http = appmax("aprovado");

    app.post("/api/webhooks/appmax?token=errado")
        .json(json!({ "data": { "order_id": ORDER } }))
        .await
        .assert_forbidden();

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn an_approved_card_pays_at_once_and_can_renew_automatically(app: Application) -> laravel::Result<()> {
    let http = appmax("aprovado");
    let company = Company::factory().expired(30).create().await?;
    let owner = owner_of(&company).await?;

    app.post("/assinatura/cobrancas")
        .acting_as(&owner)
        .form(card_form("annual", "1"))
        .await
        .assert_redirect_to("/assinatura");

    let company = Company::find_or_fail(company.id).await?;
    let today = support::today()?;

    assert_eq!(company.paid_until, Some(today.yesterday()?.checked_add(12.months())?));
    assert_eq!(company.auto_renew_plan, Some(Plan::Annual));
    assert_eq!(company.card_token.as_deref(), Some("cartao-tokenizado"));
    assert_eq!(company.card_last_digits.as_deref(), Some("0010"));

    http.assert_sent(|request| {
        request.url().ends_with("/v1/payments/tokenize")
            && request.data()["payment_data"]["credit_card"]["number"] == "4000000000000010"
    });
    http.assert_sent(|request| {
        request.url().ends_with("/v1/payments/credit-card")
            && request.data()["payment_data"]["credit_card"]["token"] == "cartao-tokenizado"
            && request.data()["payment_data"]["credit_card"].get("number").is_none()
    });

    app.get("/empresa")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .missing("company.card_token")
        .missing("company.appmax_customer_id")
        .equals("company.card_last_digits", "0010");

    Ok(())
}

#[laravel::test]
async fn a_declined_card_does_not_pay(app: Application) -> laravel::Result<()> {
    let _http = appmax_answering_card(
        "pendente",
        client::response()
            .status(422)
            .json(json!({ "message": "Transação não autorizada" })),
    );
    let company = Company::factory().create().await?;
    let owner = owner_of(&company).await?;

    app.post("/assinatura/cobrancas")
        .acting_as(&owner)
        .from("/assinatura")
        .form(card_form("monthly", "1"))
        .await
        .assert_invalid(&["card_number"]);

    let company = Company::find_or_fail(company.id).await?;

    assert_eq!(only_charge(&company).await?.status, ChargeStatus::Failed);
    assert_eq!(company.paid_until, None);
    assert_eq!(company.card_token, None);

    Ok(())
}

#[laravel::test]
async fn the_payer_needs_a_valid_document_and_phone(app: Application) -> laravel::Result<()> {
    let http = appmax("pendente");
    let company = Company::factory().create().await?;
    let owner = owner_of(&company).await?;

    app.post("/assinatura/cobrancas")
        .acting_as(&owner)
        .from("/assinatura")
        .form([
            ("plan", "monthly"),
            ("method", "pix"),
            ("document", "123"),
            ("phone", "99"),
        ])
        .await
        .assert_invalid(&["document", "phone"]);

    app.post("/assinatura/cobrancas")
        .acting_as(&owner)
        .from("/assinatura")
        .form([("plan", "monthly"), ("method", "card"), PAYER[0], PAYER[1]])
        .await
        .assert_invalid(&["card_number", "card_holder", "card_month", "card_year", "card_cvv"]);

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn only_the_owner_pays_and_sees_charges(app: Application) -> laravel::Result<()> {
    let _http = appmax("pendente");
    let company = Company::factory().create().await?;
    let member = User::factory().recycle(&company).member().create().await?;
    let charge = create!(SubscriptionCharge {
        company_id: company.id,
        plan: Plan::Monthly,
        method: ChargeMethod::Pix,
        status: ChargeStatus::Pending,
        amount_cents: 5990,
        months: 1,
        appmax_order_id: Some(ORDER),
    })
    .await?;

    let mut form = vec![("plan", "monthly"), ("method", "pix")];
    form.extend(PAYER);

    app.post("/assinatura/cobrancas")
        .acting_as(&member)
        .form(form)
        .await
        .assert_forbidden();

    app.get(format!("/assinatura/cobrancas/{}", charge.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    let stranger = owner_of(&Company::factory().create().await?).await?;

    app.get(format!("/assinatura/cobrancas/{}", charge.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_blocked_company_can_still_pay(app: Application) -> laravel::Result<()> {
    let _http = appmax("aprovado");
    let company = Company::factory().expired(30).create().await?;
    let owner = owner_of(&company).await?;

    app.post("/assinatura/cobrancas")
        .acting_as(&owner)
        .form(card_form("monthly", "0"))
        .await
        .assert_redirect_to("/assinatura");

    let company = Company::find_or_fail(company.id).await?;

    assert!(!company.subscription(support::today()?).read_only);
    assert_eq!(company.card_token, None);

    Ok(())
}

#[laravel::test]
async fn the_saved_card_is_charged_the_day_before_access_ends(app: Application) -> laravel::Result<()> {
    let http = appmax("aprovado");
    let tomorrow = support::today()?.tomorrow()?;
    let mut company = Company::factory().create().await?;

    laravel::model::update!(company {
        trial_ends_on: tomorrow,
        appmax_customer_id: Some(77),
        auto_renew_plan: Some(Plan::Monthly),
        card_token: Some("cartao-tokenizado".to_owned()),
    })
    .await?;

    app.command("subscription:renew").await.assert_successful();
    app.command("subscription:renew").await.assert_successful();

    let company = Company::find_or_fail(company.id).await?;

    assert_eq!(company.paid_until, Some(tomorrow.checked_add(1.month())?));
    assert_eq!(card_payments(&http), 1);

    Ok(())
}

#[laravel::test]
async fn a_saved_card_is_not_charged_early(app: Application) -> laravel::Result<()> {
    let http = appmax("aprovado");
    let mut company = Company::factory().create().await?;

    laravel::model::update!(company {
        appmax_customer_id: Some(77),
        auto_renew_plan: Some(Plan::Monthly),
        card_token: Some("cartao-tokenizado".to_owned()),
    })
    .await?;

    app.command("subscription:renew").await.assert_successful();

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn turning_off_auto_renewal_forgets_the_card(app: Application) -> laravel::Result<()> {
    let mut company = Company::factory().create().await?;
    let owner = owner_of(&company).await?;

    laravel::model::update!(company {
        auto_renew_plan: Some(Plan::Monthly),
        card_token: Some("cartao-tokenizado".to_owned()),
        card_last_digits: Some("0010".to_owned()),
    })
    .await?;

    app.delete("/assinatura/renovacao-automatica")
        .acting_as(&owner)
        .await
        .assert_redirect_to("/assinatura");

    let company = Company::find_or_fail(company.id).await?;

    assert_eq!(company.auto_renew_plan, None);
    assert_eq!(company.card_token, None);
    assert_eq!(company.card_last_digits, None);

    Ok(())
}

#[laravel::test]
async fn reconciling_confirms_pending_charges(app: Application) -> laravel::Result<()> {
    let _http = appmax("aprovado");
    let company = Company::factory().create().await?;

    create!(SubscriptionCharge {
        company_id: company.id,
        plan: Plan::Monthly,
        method: ChargeMethod::Boleto,
        status: ChargeStatus::Pending,
        amount_cents: 5990,
        months: 1,
        appmax_order_id: Some(ORDER),
    })
    .await?;

    app.command("subscription:reconcile").await.assert_successful();

    assert_eq!(only_charge(&company).await?.status, ChargeStatus::Paid);
    assert!(Company::find_or_fail(company.id).await?.paid_until.is_some());

    Ok(())
}
