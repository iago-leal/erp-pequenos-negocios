use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Billing {
    /// The price of a month of the plan, in reais, as shown to customers.
    #[env("BILLING_PRICE", default = "59.90")]
    pub price: String,

    /// The price of a year of the plan paid at once, in reais.
    #[env("BILLING_ANNUAL_PRICE", default = "599.00")]
    pub annual_price: String,

    /// How many days a new company may use the system before paying.
    #[env("BILLING_TRIAL_DAYS", default = 14)]
    pub trial_days: i64,

    /// How many days past the end of access the company keeps writing before it turns read-only.
    #[env("BILLING_GRACE_DAYS", default = 7)]
    pub grace_days: i64,
}
