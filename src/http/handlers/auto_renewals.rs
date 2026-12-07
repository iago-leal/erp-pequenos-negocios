use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::subscriptions;
use crate::models::{Company, Plan, User};

pub async fn destroy(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    laravel::abort_if(!user.is_owner(), 403)?;

    let mut company = Company::find_or_fail(user.company_id).await?;

    update!(company {
        auto_renew_plan: None::<Plan>,
        card_token: None::<String>,
        card_last_digits: None::<String>,
    })
    .await?;

    inertia::flash("success", "Renovação automática desligada. O cartão salvo foi apagado.")?;

    Ok(redirect!(subscriptions::show))
}
