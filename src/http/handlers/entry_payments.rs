use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::models::FinancialEntry;
use crate::support;

#[laravel::input]
#[validate(authenticated)]
pub struct PaymentForm {
    pub paid_on: Option<Date>,
}

pub async fn store(mut financial_entry: FinancialEntry, Valid(form): Valid<PaymentForm>) -> laravel::Result<Redirect> {
    let paid_on = match form.paid_on {
        Some(date) => date,
        None => support::today()?,
    };

    update!(financial_entry { paid_on }).await?;

    inertia::flash("success", "Pagamento registrado.")?;

    Ok(Redirect::back())
}

pub async fn destroy(mut financial_entry: FinancialEntry) -> laravel::Result<Redirect> {
    update!(financial_entry { paid_on: None::<Date> }).await?;

    inertia::flash("success", "Pagamento estornado.")?;

    Ok(Redirect::back())
}
