use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::config::appmax::Appmax;
use crate::config::billing::Billing;
use crate::models::{Company, SubscriptionCharge, User};

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let billing = laravel::config().section::<Billing>().clone();
    let online_payment = laravel::config().section::<Appmax>().enabled();
    let can_manage = user.is_owner();
    let company = Company::find_or_fail(user.company_id).await?;

    let charges = if can_manage {
        SubscriptionCharge::query()
            .filter(SubscriptionCharge::company_id.eq(company.id))
            .order_by(SubscriptionCharge::id.desc())
            .limit(10)
            .get()
            .await?
    } else {
        Vec::new()
    };

    Ok(inertia::render(
        "Billing/Show",
        props! {
            price => billing.price,
            annual_price => billing.annual_price,
            trial_days => billing.trial_days,
            grace_days => billing.grace_days,
            can_manage,
            online_payment,
            auto_renew_plan => company.auto_renew_plan,
            card_last_digits => company.card_last_digits,
            charges,
        },
    ))
}
