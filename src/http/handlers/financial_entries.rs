use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Customer, EntryKind, FinancialEntry, Supplier};
use crate::support;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EntryStatus {
    Open,
    Overdue,
    Paid,
}

#[laravel::query]
#[derive(Serialize)]
pub struct EntryFilters {
    pub kind: Option<EntryKind>,
    pub status: Option<EntryStatus>,
    pub from: Option<Date>,
    pub to: Option<Date>,
}

#[laravel::input(fills = FinancialEntry)]
#[validate(authenticated)]
pub struct EntryForm {
    #[validate(invalid = "Escolha entre conta a receber e conta a pagar.")]
    pub kind: EntryKind,
    #[validate(
        required.message("Informe a descrição."),
        max_length(255).message("Use no máximo :max caracteres.")
    )]
    pub description: String,
    #[validate(
        required.message("Informe o valor."),
        min_value(0.01).message("O valor deve ser maior que zero.")
    )]
    pub amount: Decimal,
    #[validate(required.message("Informe o vencimento."))]
    pub due_on: Date,
    #[validate(exists(Customer::id).message("Cliente não encontrado."))]
    pub customer_id: Option<u64>,
    #[validate(exists(Supplier::id).message("Fornecedor não encontrado."))]
    pub supplier_id: Option<u64>,
    #[validate(max_length(2000).message("Use no máximo :max caracteres."))]
    pub notes: Option<String>,
}

#[derive(Serialize)]
pub struct Summary {
    receivable_open: Decimal,
    receivable_overdue: Decimal,
    payable_open: Decimal,
    payable_overdue: Decimal,
    received_this_month: Decimal,
    paid_this_month: Decimal,
}

pub async fn index(Query(filters): Query<EntryFilters>) -> laravel::Result<Page> {
    let today = support::today()?;

    let status = filters.status.map(|status| match status {
        EntryStatus::Open => FinancialEntry::is_open(),
        EntryStatus::Overdue => FinancialEntry::is_overdue(today),
        EntryStatus::Paid => FinancialEntry::paid_on.is_not_null(),
    });

    let entries = FinancialEntry::query()
        .filter(filters.kind.map(|kind| FinancialEntry::kind.eq(kind)))
        .filter(status)
        .filter(filters.from.map(|from| FinancialEntry::due_on.ge(from)))
        .filter(filters.to.map(|to| FinancialEntry::due_on.le(to)))
        .with((FinancialEntry::customer, FinancialEntry::supplier))
        .order_by(FinancialEntry::due_on)
        .order_by(FinancialEntry::id)
        .paginate(30)
        .await?
        .appends(&filters);

    let summary = summary(today).await?;

    Ok(inertia::render(
        "FinancialEntries/Index",
        props! { entries, summary, filters, today },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    let (customers, suppliers) = parties().await?;

    Ok(inertia::render(
        "FinancialEntries/Form",
        props! { customers, suppliers },
    ))
}

pub async fn store(Valid(input): Valid<EntryForm>) -> laravel::Result<Redirect> {
    create!(FinancialEntry { ..input }).await?;

    inertia::flash("success", "Lançamento registrado.")?;

    Ok(redirect!(index))
}

pub async fn edit(financial_entry: FinancialEntry) -> laravel::Result<Page> {
    let (customers, suppliers) = parties().await?;

    Ok(inertia::render(
        "FinancialEntries/Form",
        props! { entry => financial_entry, customers, suppliers },
    ))
}

pub async fn update(mut financial_entry: FinancialEntry, Valid(input): Valid<EntryForm>) -> laravel::Result<Redirect> {
    if financial_entry.sale_id.is_some() {
        return refuse_sale_entry();
    }

    update!(financial_entry { ..input }).await?;

    inertia::flash("success", "Lançamento atualizado.")?;

    Ok(redirect!(index))
}

pub async fn destroy(financial_entry: FinancialEntry) -> laravel::Result<Redirect> {
    if financial_entry.sale_id.is_some() {
        return refuse_sale_entry();
    }

    financial_entry.delete().await?;

    inertia::flash("success", "Lançamento excluído.")?;

    Ok(redirect!(index))
}

fn refuse_sale_entry() -> laravel::Result<Redirect> {
    inertia::flash(
        "error",
        "Este lançamento foi gerado por uma venda. Para desfazê-lo, cancele a venda.",
    )?;

    Ok(Redirect::back())
}

async fn parties() -> laravel::Result<(Vec<Customer>, Vec<Supplier>)> {
    let customers = Customer::query().order_by(Customer::name).get().await?;
    let suppliers = Supplier::query().order_by(Supplier::name).get().await?;

    Ok((customers, suppliers))
}

async fn summary(today: Date) -> laravel::Result<Summary> {
    let month_start = today.first_of_month();

    let total = async |condition| {
        Ok::<_, laravel::Error>(
            FinancialEntry::query()
                .filter(condition)
                .sum::<Decimal>(FinancialEntry::amount)
                .await?
                .unwrap_or_default(),
        )
    };

    let receivable = FinancialEntry::kind.eq(EntryKind::Receivable);
    let payable = FinancialEntry::kind.eq(EntryKind::Payable);
    let paid_this_month = FinancialEntry::paid_on.ge(month_start);

    Ok(Summary {
        receivable_open: total(receivable.clone() & FinancialEntry::is_open()).await?,
        receivable_overdue: total(receivable.clone() & FinancialEntry::is_overdue(today)).await?,
        payable_open: total(payable.clone() & FinancialEntry::is_open()).await?,
        payable_overdue: total(payable.clone() & FinancialEntry::is_overdue(today)).await?,
        received_this_month: total(receivable & paid_this_month.clone()).await?,
        paid_this_month: total(payable & paid_this_month).await?,
    })
}
