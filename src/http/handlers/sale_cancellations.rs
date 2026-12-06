use laravel::inertia;
use laravel::prelude::*;

use crate::actions::sales as sale_actions;
use crate::http::handlers::sales;
use crate::models::{Sale, User};

pub async fn store(Authenticated(user): Authenticated<User>, sale: Sale) -> laravel::Result<Redirect> {
    user.reach(sale.company_id).authorize()?;

    let sale = sale_actions::cancel(sale).await?;

    inertia::flash("success", format!("Venda #{} cancelada e estoque devolvido.", sale.id))?;

    Ok(redirect!(sales::show, &sale))
}
