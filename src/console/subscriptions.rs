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

/// Charge the saved card of every company whose access ends tomorrow.
#[command("subscription:renew")]
pub async fn renew(console: &mut Console) -> laravel::Result<u8> {
    let companies = Company::query()
        .filter(!Company::auto_renew_plan.is_null() & !Company::card_token.is_null())
        .get()
        .await?;

    for company in companies {
        match subscriptions::renew(&company).await {
            Ok(Some(charge)) => console.info(format!("{}: cobrança {} {:?}.", company.name, charge.id, charge.status)),
            Ok(None) => {}
            Err(error) => {
                tracing::error!(company = company.id, %error, "could not renew the subscription");
                console.error(format!("{}: não foi possível renovar.", company.name));
            }
        }
    }

    Ok(0)
}

/// Check at Appmax the charges still waiting for payment.
#[command("subscription:reconcile")]
pub async fn reconcile() -> laravel::Result<u8> {
    subscriptions::reconcile().await?;

    Ok(0)
}
