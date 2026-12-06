use laravel::inertia;
use laravel::prelude::*;

use crate::actions::sales as sale_actions;
use crate::http::handlers::sales;
use crate::models::Sale;

pub async fn store(sale: Sale) -> laravel::Result<Redirect> {
    let sale = sale_actions::cancel(sale).await?;

    inertia::flash("success", format!("Venda #{} cancelada e estoque devolvido.", sale.id))?;

    Ok(redirect!(sales::show, &sale))
}
