use laravel::console::{Console, command};

use crate::actions::subscriptions;
use crate::models::Company;

/// Record a subscription payment received outside the system.
#[command("subscription:pay")]
pub async fn pay(
    /// The ID of the company that paid.
    company: u64,
    /// How many months the payment covers.
    #[arg(long, default_value_t = 1)]
    months: i64,
    /// The payment is for the annual plan, which covers 12 months.
    #[arg(long, conflicts_with = "months")]
    annual: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let months = if annual { 12 } else { months };

    if months < 1 {
        console.error("Informe pelo menos 1 mês.");

        return Ok(1);
    }

    let mut company = Company::find_or_fail(company).await?;

    subscriptions::record_payment(&mut company, months).await?;

    console.success(format!(
        "Pagamento registrado: {} tem acesso até {}.",
        company.name,
        company.access_until().strftime("%d/%m/%Y")
    ));

    Ok(0)
}
