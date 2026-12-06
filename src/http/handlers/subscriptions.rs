use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::config::billing::Billing;
use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> Page {
    let billing = laravel::config().section::<Billing>().clone();
    let can_manage = user.is_owner();

    inertia::render(
        "Billing/Show",
        props! {
            price => billing.price,
            annual_price => billing.annual_price,
            trial_days => billing.trial_days,
            grace_days => billing.grace_days,
            can_manage,
        },
    )
}
