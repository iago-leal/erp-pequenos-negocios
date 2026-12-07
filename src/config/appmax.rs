use laravel::config::Section;

/// Credentials of the store's own Appmax account, used to charge the subscriptions.
#[derive(Debug, Clone, Section)]
pub struct Appmax {
    #[env("APPMAX_AUTH_URL", default = "https://auth.sandboxappmax.com.br")]
    pub auth_url: String,

    #[env("APPMAX_API_URL", default = "https://api.sandboxappmax.com.br")]
    pub api_url: String,

    #[env("APPMAX_CLIENT_ID")]
    pub client_id: Option<String>,

    #[env("APPMAX_CLIENT_SECRET")]
    pub client_secret: Option<String>,

    /// A secret sent as `?token=` in the webhook address registered at Appmax, so strangers cannot
    /// make the app call Appmax on their behalf. The webhook never trusts its body either way.
    #[env("APPMAX_WEBHOOK_TOKEN")]
    pub webhook_token: Option<String>,
}

impl Appmax {
    pub fn enabled(&self) -> bool {
        self.client_id.as_deref().is_some_and(|id| !id.is_empty())
            && self.client_secret.as_deref().is_some_and(|secret| !secret.is_empty())
    }
}
