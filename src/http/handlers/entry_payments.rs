use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::models::{FinancialEntry, User};
use crate::support;

#[laravel::input]
#[validate(authenticated)]
pub struct PaymentForm {
    pub paid_on: Option<Date>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut financial_entry: FinancialEntry,
    Valid(form): Valid<PaymentForm>,
) -> laravel::Result<Redirect> {
    user.reach(financial_entry.company_id).authorize()?;

    let paid_on = match form.paid_on {
        Some(date) => date,
        None => support::today()?,
    };

    update!(financial_entry { paid_on }).await?;

    inertia::flash("success", "Pagamento registrado.")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut financial_entry: FinancialEntry,
) -> laravel::Result<Redirect> {
    user.reach(financial_entry.company_id).authorize()?;

    update!(financial_entry { paid_on: None::<Date> }).await?;

    inertia::flash("success", "Pagamento estornado.")?;

    Ok(Redirect::back())
}
