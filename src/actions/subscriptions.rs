use laravel::model::update;
use laravel::time::ToSpan;
use laravel::time::civil::Date;

use crate::config::billing::Billing;
use crate::models::Company;
use crate::support;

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
