use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::appmax_webhooks;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/webhooks/appmax", appmax_webhooks::store);

    route.fallback(async || laravel::abort(404));
}
