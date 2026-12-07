use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::config::billing::Billing;
use crate::models::Company;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    Monthly,
    Annual,
}

impl Plan {
    pub fn months(self) -> i32 {
        match self {
            Plan::Monthly => 1,
            Plan::Annual => 12,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Plan::Monthly => "Plano mensal",
            Plan::Annual => "Plano anual",
        }
    }

    /// The price of the plan in centavos, read from the prices shown on the billing page.
    pub fn amount_cents(self) -> laravel::Result<i32> {
        let config = laravel::config();
        let billing = config.section::<Billing>();
        let price = match self {
            Plan::Monthly => &billing.price,
            Plan::Annual => &billing.annual_price,
        };

        cents(price).ok_or_else(|| laravel::Error::msg(format!("invalid plan price: {price}")))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ChargeMethod {
    Pix,
    Boleto,
    Card,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ChargeStatus {
    Pending,
    Paid,
    Failed,
}

/// One attempt to collect a subscription payment through Appmax.
#[model]
pub struct SubscriptionCharge {
    pub id: u64,
    pub company_id: u64,
    pub plan: Plan,
    pub method: ChargeMethod,
    pub status: ChargeStatus,
    pub amount_cents: i32,
    pub months: i32,
    pub appmax_order_id: Option<i64>,
    pub pix_emv: Option<String>,
    pub pix_qrcode: Option<String>,
    pub boleto_url: Option<String>,
    pub boleto_line: Option<String>,
    pub paid_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub company: BelongsTo<Company>,
}

impl SubscriptionCharge {
    pub fn is_pending(&self) -> bool {
        self.status == ChargeStatus::Pending
    }
}

/// Turns a price such as "59.90" or "599" into centavos.
fn cents(price: &str) -> Option<i32> {
    let (reais, centavos) = price.trim().split_once('.').unwrap_or((price.trim(), "0"));

    if centavos.is_empty() || centavos.len() > 2 || !centavos.bytes().all(|digit| digit.is_ascii_digit()) {
        return None;
    }

    let centavos: i32 = format!("{centavos:0<2}").parse().ok()?;

    reais.parse::<i32>().ok()?.checked_mul(100)?.checked_add(centavos)
}

#[cfg(test)]
mod tests {
    use super::cents;

    #[test]
    fn prices_become_centavos() {
        assert_eq!(cents("59.90"), Some(5990));
        assert_eq!(cents("599.00"), Some(59900));
        assert_eq!(cents("599"), Some(59900));
        assert_eq!(cents("10.5"), Some(1050));
        assert_eq!(cents("10.555"), None);
        assert_eq!(cents("abc"), None);
    }
}
