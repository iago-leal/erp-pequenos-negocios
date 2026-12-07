pub mod appmax;

use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::config::business::Business;
use crate::models::User;

pub fn today() -> laravel::Result<Date> {
    let config = laravel::config();
    let timezone = &config.section::<Business>().timezone;

    Ok(laravel::now().in_tz(timezone)?.date())
}

/// The company of the signed-in user, for validation rules that must only see its records.
pub async fn company_id(request: &Request) -> laravel::Result<u64> {
    let user = request.user::<User>().await?.or_abort(401)?;

    Ok(user.company_id)
}
