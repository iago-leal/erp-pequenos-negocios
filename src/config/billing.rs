use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Billing {
    /// The monthly price of the plan, in reais, as shown to customers.
    #[env("BILLING_PRICE", default = "49.90")]
    pub price: String,

    /// How many days a new company may use the system before paying.
    #[env("BILLING_TRIAL_DAYS", default = 14)]
    pub trial_days: i64,

    /// How many days past the end of access the company keeps writing before it turns read-only.
    #[env("BILLING_GRACE_DAYS", default = 7)]
    pub grace_days: i64,
}
