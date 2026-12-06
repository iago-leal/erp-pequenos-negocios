use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::filters::Search;
use crate::models::Supplier;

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

pub async fn index(Query(filters): Query<Search>) -> laravel::Result<Page> {
    let suppliers = Supplier::query()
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

pub async fn store(Valid(input): Valid<SupplierForm>) -> laravel::Result<Redirect> {
    create!(Supplier { ..input }).await?;

    inertia::flash("success", "Fornecedor cadastrado.")?;

    Ok(redirect!(index))
}

pub async fn edit(supplier: Supplier) -> Page {
    inertia::render("Suppliers/Form", props! { supplier })
}

pub async fn update(mut supplier: Supplier, Valid(input): Valid<SupplierForm>) -> laravel::Result<Redirect> {
    update!(supplier { ..input }).await?;

    inertia::flash("success", "Fornecedor atualizado.")?;

    Ok(redirect!(index))
}

pub async fn destroy(supplier: Supplier) -> laravel::Result<Redirect> {
    supplier.delete().await?;

    inertia::flash("success", "Fornecedor excluído.")?;

    Ok(redirect!(index))
}
