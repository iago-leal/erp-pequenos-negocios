use laravel::prelude::*;
use serde_json::Value;

use crate::actions::subscriptions;
use crate::config::appmax::Appmax;
use crate::models::SubscriptionCharge;

#[laravel::query]
pub struct WebhookQuery {
    pub token: Option<String>,
}

/// Appmax posts order events here. The body is not signed, so it only says which order to look
/// at: the payment is recorded after the order is read back from the Appmax API.
pub async fn store(Query(query): Query<WebhookQuery>, Json(event): Json<Value>) -> laravel::Result<StatusCode> {
    let config = laravel::config().section::<Appmax>().clone();

    if let Some(expected) = config.webhook_token.as_deref().filter(|token| !token.is_empty())
        && query.token.as_deref() != Some(expected)
    {
        return Ok(StatusCode::FORBIDDEN);
    }

    let Some(order_id) = order_id(&event) else {
        return Ok(StatusCode::OK);
    };

    let Some(charge) = SubscriptionCharge::first_where(SubscriptionCharge::appmax_order_id.eq(order_id)).await? else {
        return Ok(StatusCode::OK);
    };

    let id = charge.id;

    if let Err(error) = subscriptions::sync(charge).await {
        tracing::warn!(charge = id, %error, "could not check the subscription charge at Appmax");

        // Asks Appmax to deliver the event again later.
        return Ok(StatusCode::SERVICE_UNAVAILABLE);
    }

    Ok(StatusCode::OK)
}

/// Appmax uses a few payload shapes; the order id is in `data.order_id`, or in `data.id` when the
/// data is the order itself.
fn order_id(event: &Value) -> Option<i64> {
    let data = &event["data"];
    let as_id = |value: &Value| value.as_i64().or_else(|| value.as_str()?.parse().ok());

    as_id(&data["order_id"])
        .or_else(|| as_id(&data["order"]["id"]))
        .or_else(|| data.get("customer_id").and_then(|_| as_id(&data["id"])))
        .or_else(|| as_id(&event["order_id"]))
}
