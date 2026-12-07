use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, ValidRequest};

use crate::actions::subscriptions::{self, Payment};
use crate::config::appmax::Appmax;
use crate::http::handlers::subscriptions as billing;
use crate::models::{ChargeMethod, ChargeStatus, Company, CompanyPolicy, Plan, SubscriptionCharge, User};
use crate::support::appmax::{Card, Payer};

#[laravel::input]
#[validate(authorize(CompanyPolicy::update))]
pub struct ChargeForm {
    #[validate(invalid = "Escolha o plano.")]
    pub plan: Plan,
    #[validate(invalid = "Escolha a forma de pagamento.")]
    pub method: ChargeMethod,
    #[validate(required.message("Informe o CPF ou o CNPJ de quem paga."))]
    pub document: String,
    #[validate(required.message("Informe um telefone com DDD."))]
    pub phone: String,
    #[validate(required_if(method, "card").message("Informe o número do cartão."))]
    pub card_number: Option<String>,
    #[validate(required_if(method, "card").message("Informe o nome impresso no cartão."))]
    pub card_holder: Option<String>,
    #[validate(required_if(method, "card").message("Informe o mês de validade."))]
    pub card_month: Option<String>,
    #[validate(required_if(method, "card").message("Informe o ano de validade."))]
    pub card_year: Option<String>,
    #[validate(required_if(method, "card").message("Informe o código de segurança."))]
    pub card_cvv: Option<String>,
    #[serde(default)]
    pub auto_renew: bool,
}

fn digits(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    form: ValidRequest<ChargeForm>,
) -> laravel::Result<Redirect> {
    if !laravel::config().section::<Appmax>().enabled() {
        return Err(InvalidInput::new()
            .with(
                "method",
                "O pagamento on-line ainda não está disponível. Fale com o suporte.",
            )
            .into());
    }

    let document = digits(&form.document);
    let phone = digits(&form.phone);
    let mut errors = InvalidInput::new();

    if !matches!(document.len(), 11 | 14) {
        errors = errors.with("document", "Informe um CPF com 11 dígitos ou um CNPJ com 14 dígitos.");
    }
    if !matches!(phone.len(), 10 | 11) {
        errors = errors.with("phone", "Informe o telefone com DDD, como (11) 91234-5678.");
    }

    let card_number = digits(form.card_number.as_deref().unwrap_or_default());
    let card_month = digits(form.card_month.as_deref().unwrap_or_default());
    let card_year = digits(form.card_year.as_deref().unwrap_or_default());
    let card_cvv = digits(form.card_cvv.as_deref().unwrap_or_default());

    if form.method == ChargeMethod::Card {
        if !(13..=19).contains(&card_number.len()) {
            errors = errors.with("card_number", "Confira o número do cartão.");
        }
        if !matches!(card_month.parse::<u8>(), Ok(1..=12)) {
            errors = errors.with("card_month", "Informe o mês de 1 a 12.");
        }
        if !matches!(card_year.len(), 2 | 4) {
            errors = errors.with("card_year", "Informe o ano com 2 ou 4 dígitos.");
        }
        if !matches!(card_cvv.len(), 3 | 4) {
            errors = errors.with("card_cvv", "O código tem 3 ou 4 dígitos.");
        }
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    let mut company = Company::find_or_fail(user.company_id).await?;
    let ip = form.request().ip().to_string();
    let payer = Payer {
        name: &user.name,
        email: &user.email,
        phone: &phone,
        document: &document,
        ip: &ip,
    };
    let payment = match form.method {
        ChargeMethod::Pix => Payment::Pix,
        ChargeMethod::Boleto => Payment::Boleto,
        ChargeMethod::Card => Payment::Card {
            card: Card {
                number: &card_number,
                cvv: &card_cvv,
                expiration_month: &card_month,
                expiration_year: &card_year,
                holder_name: form.card_holder.as_deref().unwrap_or_default().trim(),
            },
            auto_renew: form.auto_renew,
        },
    };

    let charge = match subscriptions::charge(&mut company, form.plan, &payer, payment).await {
        Ok(charge) => charge,
        Err(error) => {
            tracing::error!(company = company.id, %error, "could not start a subscription charge at Appmax");

            return Err(InvalidInput::new()
                .with(
                    "method",
                    "Não foi possível iniciar o pagamento agora. Confira os dados e tente de novo em alguns minutos.",
                )
                .into());
        }
    };

    match (charge.method, charge.status) {
        (ChargeMethod::Card, ChargeStatus::Failed) => Err(InvalidInput::new()
            .with(
                "card_number",
                "O cartão foi recusado. Confira os dados ou use outro cartão.",
            )
            .into()),
        (_, ChargeStatus::Paid) => {
            inertia::flash("success", "Pagamento aprovado. Obrigado!")?;

            Ok(redirect!(billing::show))
        }
        _ => Ok(redirect!(show, &charge)),
    }
}

pub async fn show(Authenticated(user): Authenticated<User>, charge: SubscriptionCharge) -> laravel::Result<Page> {
    user.reach(charge.company_id).authorize()?;

    laravel::abort_if(!user.is_owner(), 403)?;

    let id = charge.id;
    let charge = if charge.is_pending() {
        match subscriptions::sync(charge).await {
            Ok(charge) => charge,
            Err(error) => {
                tracing::warn!(charge = id, %error, "could not check the subscription charge at Appmax");

                SubscriptionCharge::find_or_fail(id).await?
            }
        }
    } else {
        charge
    };

    Ok(inertia::render("Billing/Charge", props! { charge }))
}
