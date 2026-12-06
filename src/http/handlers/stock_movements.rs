use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::stock::{self, Movement};
use crate::models::{EntryKind, FinancialEntry, MovementKind, Product, StockMovement, Supplier};

#[laravel::query]
#[derive(Serialize)]
pub struct MovementFilters {
    pub product_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct MovementForm {
    #[validate(
        required.message("Escolha o produto."),
        exists(Product::id).message("Produto não encontrado.")
    )]
    pub product_id: u64,
    #[validate(
        required.message("Escolha o tipo de movimentação."),
        one_of("entry", "exit", "adjustment").message("Tipo de movimentação inválido.")
    )]
    pub kind: MovementKind,
    #[validate(
        required.message("Informe a quantidade."),
        min_value(0).message("A quantidade não pode ser negativa.")
    )]
    pub quantity: Decimal,
    #[validate(exists(Supplier::id).message("Fornecedor não encontrado."))]
    pub supplier_id: Option<u64>,
    #[validate(min_value(0).message("O custo não pode ser negativo."))]
    pub unit_cost: Option<Decimal>,
    pub payable_due_on: Option<Date>,
    #[validate(max_length(255).message("Use no máximo :max caracteres."))]
    pub notes: Option<String>,
}

pub async fn index(Query(filters): Query<MovementFilters>) -> laravel::Result<Page> {
    let movements = StockMovement::query()
        .filter(filters.product_id.map(|id| StockMovement::product_id.eq(id)))
        .with((StockMovement::product, StockMovement::supplier))
        .latest(StockMovement::created_at)
        .order_by(StockMovement::id.desc())
        .paginate(30)
        .await?
        .appends(&filters);

    let products = Product::query().order_by(Product::name).get().await?;

    Ok(inertia::render(
        "StockMovements/Index",
        props! { movements, products, filters },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    let products = Product::query()
        .filter(Product::active.eq(true))
        .order_by(Product::name)
        .get()
        .await?;

    let suppliers = Supplier::query().order_by(Supplier::name).get().await?;

    Ok(inertia::render("StockMovements/Create", props! { products, suppliers }))
}

pub async fn store(Valid(form): Valid<MovementForm>) -> laravel::Result<Redirect> {
    let mut product = Product::find_or_fail(form.product_id).await?;
    let change = stock_change(&form, &product)?;

    if form.payable_due_on.is_some() && (form.supplier_id.is_none() || form.unit_cost.is_none()) {
        invalid!(payable_due_on => "Para lançar a conta a pagar, informe o fornecedor e o custo unitário.");
    }

    db::transaction(async |_| {
        stock::record(Movement {
            supplier_id: form.supplier_id,
            unit_cost: form.unit_cost.clone(),
            notes: form.notes.as_deref(),
            ..Movement::new(product.id, form.kind, change)
        })
        .await?;

        if form.kind == MovementKind::Entry
            && let Some(cost) = &form.unit_cost
        {
            update!(product { cost: cost.clone() }).await?;
        }

        if let (Some(due_on), Some(cost)) = (form.payable_due_on, &form.unit_cost) {
            create!(FinancialEntry {
                kind: EntryKind::Payable,
                description: format!("Compra de {}", product.name),
                amount: (&form.quantity * cost).round(2),
                due_on,
                supplier_id: form.supplier_id,
            })
            .await?;
        }

        Ok(())
    })
    .await?;

    inertia::flash("success", "Movimentação registrada.")?;

    Ok(redirect!(index))
}

fn stock_change(form: &MovementForm, product: &Product) -> laravel::Result<Decimal> {
    if form.kind != MovementKind::Adjustment && form.quantity.is_zero() {
        invalid!(quantity => "A quantidade deve ser maior que zero.");
    }

    match form.kind {
        MovementKind::Entry => Ok(form.quantity.clone()),
        MovementKind::Exit if form.quantity > product.stock => {
            invalid!(quantity => format!("Estoque insuficiente: restam {} {}.", product.stock.normalized(), product.unit))
        }
        MovementKind::Exit => Ok(-&form.quantity),
        _ => Ok(&form.quantity - &product.stock),
    }
}
