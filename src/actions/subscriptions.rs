use laravel::db::{self, col};
use laravel::model::{create, update};
use laravel::time::ToSpan;
use laravel::time::civil::Date;

use crate::config::billing::Billing;
use crate::models::{ChargeMethod, ChargeStatus, Company, Plan, SubscriptionCharge};
use crate::support;
use crate::support::appmax::{self, Card, Payer};

/// The last day of the free trial for a company signing up today.
pub fn trial_end() -> laravel::Result<Date> {
    let trial_days = laravel::config().section::<Billing>().trial_days;

    Ok(support::today()?.checked_add(trial_days.days())?)
}

/// Records a payment for `months` months, counted from the end of the current access or from
/// today when access has already lapsed, so a payment never shortens what was already paid.
pub async fn record_payment(company: &mut Company, months: i64) -> laravel::Result<()> {
    let today = support::today()?;
    let starts_after = company.access_until().max(today.yesterday()?);
    let paid_until = starts_after.checked_add(months.months())?;

    update!(company {
        paid_until: Some(paid_until)
    })
    .await?;

    Ok(())
}

/// How the customer chose to pay on the billing page.
pub enum Payment<'a> {
    Pix,
    Boleto,
    Card { card: Card<'a>, auto_renew: bool },
}

/// Opens an Appmax order for the plan and starts paying it. Pix and boleto return a pending
/// charge with what the customer needs to pay; a card is charged at once.
pub async fn charge(
    company: &mut Company,
    plan: Plan,
    payer: &Payer<'_>,
    payment: Payment<'_>,
) -> laravel::Result<SubscriptionCharge> {
    let customer_id = match company.appmax_customer_id {
        Some(id) => id,
        None => {
            let id = appmax::create_customer(payer).await?;
            update!(company {
                appmax_customer_id: Some(id)
            })
            .await?;
            id
        }
    };

    let method = match payment {
        Payment::Pix => ChargeMethod::Pix,
        Payment::Boleto => ChargeMethod::Boleto,
        Payment::Card { .. } => ChargeMethod::Card,
    };
    let mut charge = open(company.id, plan, method, customer_id).await?;
    let order_id = charge.appmax_order_id.unwrap_or_default();

    match payment {
        Payment::Pix => {
            let pix = appmax::pix(order_id, payer.document).await?;
            update!(charge {
                pix_emv: Some(pix.emv),
                pix_qrcode: Some(pix.qrcode),
            })
            .await?;
        }
        Payment::Boleto => {
            let boleto = appmax::boleto(order_id, payer.document).await?;
            update!(charge {
                boleto_url: Some(boleto.url),
                boleto_line: Some(boleto.line),
            })
            .await?;
        }
        Payment::Card { card, auto_renew } => {
            let token = appmax::tokenize(&card).await?;
            let holder = Some((card.holder_name, payer.document));

            if !appmax::pay_with_card(order_id, customer_id, &token, holder).await? {
                return fail(charge).await;
            }

            if auto_renew {
                let last_digits = card
                    .number
                    .get(card.number.len().saturating_sub(4)..)
                    .map(str::to_owned);
                update!(company {
                    auto_renew_plan: Some(plan),
                    card_token: Some(token),
                    card_last_digits: last_digits,
                })
                .await?;
            }

            charge = sync(charge).await?;
        }
    }

    Ok(charge)
}

/// Charges the saved card for the next period, a day before access ends. Returns the charge
/// when one was attempted.
pub async fn renew(company: &Company) -> laravel::Result<Option<SubscriptionCharge>> {
    let (Some(plan), Some(token), Some(customer_id)) = (
        company.auto_renew_plan,
        company.card_token.as_deref(),
        company.appmax_customer_id,
    ) else {
        return Ok(None);
    };

    let today = support::today()?;
    let subscription = company.subscription(today);

    if subscription.access_until > today.tomorrow()? || subscription.read_only || tried_today(company.id).await? {
        return Ok(None);
    }

    let charge = open(company.id, plan, ChargeMethod::Card, customer_id).await?;
    let order_id = charge.appmax_order_id.unwrap_or_default();

    if !appmax::pay_with_card(order_id, customer_id, token, None).await? {
        return fail(charge).await.map(Some);
    }

    sync(charge).await.map(Some)
}

/// Asks Appmax how the charge's order stands and records the payment once it is approved.
/// Safe to call any number of times, from the webhook, the page or the scheduler.
pub async fn sync(charge: SubscriptionCharge) -> laravel::Result<SubscriptionCharge> {
    let Some(order_id) = charge.appmax_order_id else {
        return Ok(charge);
    };

    if charge.status == ChargeStatus::Paid {
        return Ok(charge);
    }

    match appmax::order_status(order_id).await?.as_str() {
        "aprovado" | "integrado" => confirm(charge).await,
        "cancelado" | "estornado" | "recusado_por_risco" if charge.is_pending() => fail(charge).await,
        _ => Ok(charge),
    }
}

/// Checks every charge still waiting for payment, and gives up on those too old to be paid.
pub async fn reconcile() -> laravel::Result<()> {
    let cutoff = laravel::now().saturating_sub(240.hours());

    update!(SubscriptionCharge::query().filter(
        SubscriptionCharge::status.eq(ChargeStatus::Pending) & SubscriptionCharge::created_at.lt(cutoff)
    ) {
        status: ChargeStatus::Failed,
    })
    .await?;

    let pending = SubscriptionCharge::query()
        .filter(SubscriptionCharge::status.eq(ChargeStatus::Pending))
        .get()
        .await?;

    for charge in pending {
        let id = charge.id;

        if let Err(error) = sync(charge).await {
            tracing::warn!(charge = id, %error, "could not check the subscription charge at Appmax");
        }
    }

    Ok(())
}

async fn open(
    company_id: u64,
    plan: Plan,
    method: ChargeMethod,
    customer_id: i64,
) -> laravel::Result<SubscriptionCharge> {
    let amount_cents = plan.amount_cents()?;
    let sku = match plan {
        Plan::Monthly => "assinatura-mensal",
        Plan::Annual => "assinatura-anual",
    };
    let order_id = appmax::create_order(customer_id, sku, plan.name(), amount_cents).await?;

    create!(SubscriptionCharge {
        company_id,
        plan,
        method,
        status: ChargeStatus::Pending,
        amount_cents,
        months: plan.months(),
        appmax_order_id: Some(order_id),
    })
    .await
}

async fn confirm(mut charge: SubscriptionCharge) -> laravel::Result<SubscriptionCharge> {
    db::transaction(async |_| {
        // Locking the company makes two confirmations of different charges add up instead of
        // both extending from the same date.
        db::table("companies")
            .filter(col("id").eq(charge.company_id))
            .lock_for_update()
            .value::<i64>("id")
            .await?;

        let confirmed = update!(SubscriptionCharge::query().filter(
            SubscriptionCharge::id.eq(charge.id) & SubscriptionCharge::status.ne(ChargeStatus::Paid)
        ) {
            status: ChargeStatus::Paid,
            paid_at: Some(laravel::now()),
        })
        .await?;

        if confirmed == 1 {
            let mut company = Company::find_or_fail(charge.company_id).await?;
            record_payment(&mut company, charge.months.into()).await?;
        }

        Ok(())
    })
    .await?;

    charge = SubscriptionCharge::find_or_fail(charge.id).await?;

    Ok(charge)
}

async fn fail(mut charge: SubscriptionCharge) -> laravel::Result<SubscriptionCharge> {
    update!(charge {
        status: ChargeStatus::Failed
    })
    .await?;

    Ok(charge)
}

async fn tried_today(company_id: u64) -> laravel::Result<bool> {
    let since = laravel::now().saturating_sub(20.hours());

    SubscriptionCharge::query()
        .filter(SubscriptionCharge::company_id.eq(company_id) & SubscriptionCharge::created_at.gt(since))
        .exists()
        .await
}
