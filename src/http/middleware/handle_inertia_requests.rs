use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::{Company, User};
use crate::support;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user = request.user::<User>().await?;
        let company = match &user {
            Some(user) => Company::find(user.company_id).await?,
            None => None,
        };
        let subscription = match &company {
            Some(company) => Some(company.subscription(support::today()?)),
            None => None,
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            auth => props! { user, company, subscription },
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
