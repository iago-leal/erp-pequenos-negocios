use laravel::auth::Auth;
use laravel::http::{Method, Next, middleware};
use laravel::inertia;
use laravel::prelude::*;

use crate::models::{Company, User};
use crate::support;

/// Paths a blocked company still needs: leaving, changing a password, closing the company and paying.
const ALWAYS_ALLOWED: [&str; 4] = ["/logout", "/perfil/senha", "/empresa", "/assinatura"];

fn always_allowed(path: &str) -> bool {
    ALWAYS_ALLOWED.contains(&path) || path.starts_with("/assinatura/")
}

/// Once a company's subscription is blocked, its team can still read everything but change nothing.
#[middleware]
pub async fn read_only_when_blocked(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if matches!(*request.method(), Method::GET | Method::HEAD) || always_allowed(request.path()) {
        return Ok(next.run(request).await);
    }

    let Some(user) = auth.user().await? else {
        return Ok(next.run(request).await);
    };
    let company = Company::find_or_fail(user.company_id).await?;

    if company.subscription(support::today()?).read_only {
        inertia::flash(
            "error",
            "A assinatura da empresa está vencida, por isso o sistema está somente para consulta. Regularize em Assinatura.",
        )?;

        return Ok(Redirect::back().into_response());
    }

    Ok(next.run(request).await)
}
