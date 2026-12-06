use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde::Serialize;

use crate::models::{Product, SaleItem, StockMovement, User};
use crate::support;

#[laravel::query]
#[derive(Serialize)]
pub struct ProductFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    #[default]
    pub low_stock: bool,
}

#[laravel::input(fills = Product)]
pub struct ProductForm {
    #[validate(
        required.message("Informe o nome."),
        max_length(255).message("Use no máximo :max caracteres.")
    )]
    pub name: String,
    #[validate(max_length(50).message("Use no máximo :max caracteres."))]
    pub sku: Option<String>,
    #[validate(
        required.message("Informe a unidade."),
        max_length(10).message("Use no máximo :max caracteres.")
    )]
    pub unit: String,
    #[validate(
        required.message("Informe o preço de venda."),
        min_value(0).message("O preço não pode ser negativo.")
    )]
    pub price: Decimal,
    #[validate(min_value(0).message("O custo não pode ser negativo."))]
    pub cost: Decimal,
    #[validate(min_value(0).message("O estoque mínimo não pode ser negativo."))]
    pub min_stock: Decimal,
    #[serde(default)]
    pub active: bool,
}

impl ValidatesRequest for ProductForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let company = support::company_id(request).await?;
        let editing = request.route("product").and_then(|id| id.parse::<u64>().ok());

        let unique = Rule::unique(Product::sku).filter(Product::company_id.eq(company));
        let unique = match editing {
            Some(id) => unique.ignore(id),
            None => unique,
        };

        Ok(rules.field("sku", [unique.message("Este código já está em uso.")]))
    }
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ProductFilters>,
) -> laravel::Result<Page> {
    let products = Product::query()
        .filter(Product::company_id.eq(user.company_id))
        .filter(filters.search.as_deref().map(Product::matching))
        .filter(filters.low_stock.then(Product::is_low_on_stock))
        .order_by(Product::name)
        .order_by(Product::id)
        .paginate(20)
        .await?
        .appends(&filters);

    Ok(inertia::render("Products/Index", props! { products, filters }))
}

pub async fn create() -> Page {
    inertia::render("Products/Form", props! {})
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ProductForm>,
) -> laravel::Result<Redirect> {
    create!(Product {
        company_id: user.company_id,
        ..input
    })
    .await?;

    inertia::flash("success", "Produto cadastrado.")?;

    Ok(redirect!(index))
}

pub async fn edit(Authenticated(user): Authenticated<User>, product: Product) -> laravel::Result<Page> {
    user.reach(product.company_id).authorize()?;

    Ok(inertia::render("Products/Form", props! { product }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut product: Product,
    Valid(input): Valid<ProductForm>,
) -> laravel::Result<Redirect> {
    user.reach(product.company_id).authorize()?;

    update!(product { ..input }).await?;

    inertia::flash("success", "Produto atualizado.")?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, product: Product) -> laravel::Result<Redirect> {
    user.reach(product.company_id).authorize()?;

    if has_history(&product).await? {
        inertia::flash(
            "error",
            "Este produto já tem movimentações ou vendas. Desative-o em vez de excluí-lo.",
        )?;

        return Ok(Redirect::back());
    }

    product.delete().await?;

    inertia::flash("success", "Produto excluído.")?;

    Ok(redirect!(index))
}

async fn has_history(product: &Product) -> laravel::Result<bool> {
    let moved = StockMovement::query()
        .filter(StockMovement::product_id.eq(product.id))
        .exists()
        .await?;

    let sold = SaleItem::query()
        .filter(SaleItem::product_id.eq(product.id))
        .exists()
        .await?;

    Ok(moved || sold)
}
