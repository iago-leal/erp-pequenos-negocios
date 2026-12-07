//! The few Appmax API calls the subscription needs: a customer, an order, and a way to pay it.

use laravel::cache;
use laravel::http::client::{self, PendingRequest};
use laravel::time::ToSpan;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::appmax::Appmax;

/// Who pays, as Appmax needs to know them for Pix, boleto and the card's antifraud.
pub struct Payer<'a> {
    pub name: &'a str,
    pub email: &'a str,
    pub phone: &'a str,
    pub document: &'a str,
    pub ip: &'a str,
}

/// Card details as typed by the customer. They are sent to Appmax once to get a token and are
/// never stored or logged here.
pub struct Card<'a> {
    pub number: &'a str,
    pub cvv: &'a str,
    pub expiration_month: &'a str,
    pub expiration_year: &'a str,
    pub holder_name: &'a str,
}

pub struct Pix {
    pub emv: String,
    pub qrcode: String,
}

pub struct Boleto {
    pub url: String,
    pub line: String,
}

#[derive(Deserialize)]
struct AccessToken {
    access_token: String,
}

async fn token() -> laravel::Result<String> {
    let config = laravel::config().section::<Appmax>().clone();

    // Appmax tokens last an hour; renewing a little earlier avoids using one as it expires.
    cache::remember("appmax:access-token", 50.minutes(), async || {
        let token: AccessToken = client::post(format!("{}/oauth2/token", config.auth_url))
            .form([
                ("grant_type", "client_credentials"),
                ("client_id", config.client_id.as_deref().unwrap_or_default()),
                ("client_secret", config.client_secret.as_deref().unwrap_or_default()),
            ])
            .ensure_successful()
            .await?
            .json()?;

        Ok(token.access_token)
    })
    .await
}

async fn api() -> laravel::Result<PendingRequest> {
    let api_url = laravel::config().section::<Appmax>().api_url.clone();

    Ok(client::base_url(api_url)
        .token(token().await?)
        .accept_json()
        .ensure_successful())
}

/// Appmax sends ids sometimes as numbers and sometimes as strings.
fn id(value: &Value) -> Option<i64> {
    value.as_i64().or_else(|| value.as_str()?.parse().ok())
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

fn missing(what: &str) -> laravel::Error {
    laravel::Error::msg(format!("Appmax did not return {what}"))
}

pub async fn create_customer(payer: &Payer<'_>) -> laravel::Result<i64> {
    let (first_name, last_name) = payer.name.trim().split_once(' ').unwrap_or((payer.name.trim(), ""));

    let response: Value = api()
        .await?
        .post("/v1/customers")
        .json(json!({
            "first_name": first_name,
            "last_name": last_name.trim(),
            "email": payer.email,
            "phone": payer.phone,
            "document_number": payer.document,
            "ip": payer.ip,
        }))
        .await?
        .json()?;

    id(&response["data"]["customer"]["id"]).ok_or_else(|| missing("the customer id"))
}

pub async fn create_order(customer_id: i64, sku: &str, name: &str, amount_cents: i32) -> laravel::Result<i64> {
    let response: Value = api()
        .await?
        .post("/v1/orders")
        .json(json!({
            "customer_id": customer_id,
            "products_value": amount_cents,
            "discount_value": 0,
            "shipping_value": 0,
            "products": [{
                "sku": sku,
                "name": name,
                "quantity": 1,
                "unit_value": amount_cents,
                "type": "digital",
            }],
        }))
        .await?
        .json()?;

    id(&response["data"]["order"]["id"]).ok_or_else(|| missing("the order id"))
}

pub async fn pix(order_id: i64, document: &str) -> laravel::Result<Pix> {
    let response: Value = api()
        .await?
        .post("/v1/payments/pix")
        .json(json!({
            "order_id": order_id,
            "payment_data": { "pix": { "document_number": document } },
        }))
        .await?
        .json()?;

    let payment = &response["data"]["payment"];
    let pix = Pix {
        emv: text(&payment["pix_emv"]),
        qrcode: text(&payment["pix_qrcode"]),
    };

    if pix.emv.is_empty() {
        return Err(missing("the Pix code"));
    }

    Ok(pix)
}

pub async fn boleto(order_id: i64, document: &str) -> laravel::Result<Boleto> {
    let response: Value = api()
        .await?
        .post("/v1/payments/boleto")
        .json(json!({
            "order_id": order_id,
            "payment_data": { "boleto": { "document_number": document } },
        }))
        .await?
        .json()?;

    let payment = &response["data"]["payment"];
    let boleto = Boleto {
        url: text(&payment["boleto_link_pdf"]),
        line: text(&payment["boleto_digitable_line"]),
    };

    if boleto.url.is_empty() {
        return Err(missing("the boleto"));
    }

    Ok(boleto)
}

/// Exchanges the card for a token that can be charged again on renewals.
pub async fn tokenize(card: &Card<'_>) -> laravel::Result<String> {
    let response: Value = api()
        .await?
        .post("/v1/payments/tokenize")
        .json(json!({
            "payment_data": {
                "credit_card": {
                    "number": card.number,
                    "cvv": card.cvv,
                    "expiration_month": card.expiration_month,
                    "expiration_year": card.expiration_year,
                    "holder_name": card.holder_name,
                },
            },
        }))
        .await?
        .json()?;

    let token = text(&response["data"]["token"]);

    if token.is_empty() {
        return Err(missing("the card token"));
    }

    Ok(token)
}

/// Charges a tokenized card in a single installment, with the holder when they just typed it. Returns whether the card was accepted.
pub async fn pay_with_card(
    order_id: i64,
    customer_id: i64,
    card_token: &str,
    holder: Option<(&str, &str)>,
) -> laravel::Result<bool> {
    let mut credit_card = json!({
        "token": card_token,
        "installments": 1,
        "soft_descriptor": "ERP",
    });

    if let Some((name, document)) = holder {
        credit_card["holder_name"] = json!(name);
        credit_card["holder_document_number"] = json!(document);
    }

    let response = api()
        .await?
        .post("/v1/payments/credit-card")
        .json(json!({
            "order_id": order_id,
            "customer_id": customer_id,
            "payment_data": { "credit_card": credit_card },
        }))
        .await;

    // A declined card comes back as an error status or as a payment without a reference.
    let response: Value = match response {
        Ok(response) => response.json()?,
        Err(client::Error::Status(response)) if response.status().is_client_error() => return Ok(false),
        Err(error) => return Err(error.into()),
    };

    Ok(!text(&response["data"]["payment"]["pay_reference"]).is_empty())
}

/// The order's status as Appmax reports it, such as `pendente`, `aprovado` or `cancelado`.
pub async fn order_status(order_id: i64) -> laravel::Result<String> {
    let response: Value = api()
        .await?
        .get("/v1/orders/{order}")
        .url_parameters([("order", order_id.to_string())])
        .await?
        .json()?;

    let status = text(&response["data"]["order"]["status"]);

    if status.is_empty() {
        return Err(missing("the order status"));
    }

    Ok(status)
}
