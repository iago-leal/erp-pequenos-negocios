use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::filters::Search;
use crate::models::{Supplier, User};

#[laravel::input(fills = Supplier)]
#[validate(authenticated)]
pub struct SupplierForm {
    #[validate(
        required.message("Informe o nome."),
        max_length(255).message("Use no máximo :max caracteres.")
    )]
    pub name: String,
    #[validate(max_length(18).message("Use no máximo :max caracteres."))]
    pub document: Option<String>,
    #[validate(
        email.message("Informe um e-mail válido."),
        max_length(255).message("Use no máximo :max caracteres.")
    )]
    pub email: Option<String>,
    #[validate(max_length(20).message("Use no máximo :max caracteres."))]
    pub phone: Option<String>,
    #[validate(max_length(255).message("Use no máximo :max caracteres."))]
    pub address: Option<String>,
    #[validate(max_length(2000).message("Use no máximo :max caracteres."))]
    pub notes: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>, Query(filters): Query<Search>) -> laravel::Result<Page> {
    let suppliers = Supplier::query()
        .filter(Supplier::company_id.eq(user.company_id))
        .filter(filters.search.as_deref().map(Supplier::matching))
        .order_by(Supplier::name)
        .order_by(Supplier::id)
        .paginate(20)
        .await?
        .appends(&filters);

    Ok(inertia::render("Suppliers/Index", props! { suppliers, filters }))
}

pub async fn create() -> Page {
    inertia::render("Suppliers/Form", props! {})
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SupplierForm>,
) -> laravel::Result<Redirect> {
    create!(Supplier {
        company_id: user.company_id,
        ..input
    })
    .await?;

    inertia::flash("success", "Fornecedor cadastrado.")?;

    Ok(redirect!(index))
}

pub async fn edit(Authenticated(user): Authenticated<User>, supplier: Supplier) -> laravel::Result<Page> {
    user.reach(supplier.company_id).authorize()?;

    Ok(inertia::render("Suppliers/Form", props! { supplier }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut supplier: Supplier,
    Valid(input): Valid<SupplierForm>,
) -> laravel::Result<Redirect> {
    user.reach(supplier.company_id).authorize()?;

    update!(supplier { ..input }).await?;

    inertia::flash("success", "Fornecedor atualizado.")?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, supplier: Supplier) -> laravel::Result<Redirect> {
    user.reach(supplier.company_id).authorize()?;

    supplier.delete().await?;

    inertia::flash("success", "Fornecedor excluído.")?;

    Ok(redirect!(index))
}
