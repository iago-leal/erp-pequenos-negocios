use laravel::inertia::{self, Page, props};

use crate::config::billing::Billing;

/// The public presentation of the product, open to anyone.
pub async fn show() -> Page {
    let billing = laravel::config().section::<Billing>().clone();

    inertia::render(
        "Home",
        props! {
            price => billing.price,
            annual_price => billing.annual_price,
            trial_days => billing.trial_days,
            grace_days => billing.grace_days,
        },
    )
}
