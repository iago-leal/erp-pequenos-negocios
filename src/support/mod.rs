use laravel::time::civil::Date;

use crate::config::business::Business;

pub fn today() -> laravel::Result<Date> {
    let config = laravel::config();
    let timezone = &config.section::<Business>().timezone;

    Ok(laravel::now().in_tz(timezone)?.date())
}
