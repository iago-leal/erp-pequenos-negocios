use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde::{Deserialize, Serialize};

use crate::models::{Customer, EntryKind, FinancialEntry, Supplier, User};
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
    pub customer_id: Option<u64>,
    pub supplier_id: Option<u64>,
    #[validate(max_length(2000).message("Use no máximo :max caracteres."))]
    pub notes: Option<String>,
}

impl ValidatesRequest for EntryForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let company = support::company_id(request).await?;

        Ok(rules
            .field(
                "customer_id",
                [Rule::exists(Customer::id)
                    .filter(Customer::company_id.eq(company))
                    .message("Cliente não encontrado.")],
            )
            .field(
                "supplier_id",
                [Rule::exists(Supplier::id)
                    .filter(Supplier::company_id.eq(company))
                    .message("Fornecedor não encontrado.")],
            ))
    }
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

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<EntryFilters>,
) -> laravel::Result<Page> {
    let today = support::today()?;

    let status = filters.status.map(|status| match status {
        EntryStatus::Open => FinancialEntry::is_open(),
        EntryStatus::Overdue => FinancialEntry::is_overdue(today),
        EntryStatus::Paid => FinancialEntry::paid_on.is_not_null(),
    });

    let entries = FinancialEntry::query()
        .filter(FinancialEntry::company_id.eq(user.company_id))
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

    let summary = summary(user.company_id, today).await?;

    Ok(inertia::render(
        "FinancialEntries/Index",
        props! { entries, summary, filters, today },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let (customers, suppliers) = parties(user.company_id).await?;

    Ok(inertia::render(
        "FinancialEntries/Form",
        props! { customers, suppliers },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<EntryForm>,
) -> laravel::Result<Redirect> {
    create!(FinancialEntry {
        company_id: user.company_id,
        ..input
    })
    .await?;

    inertia::flash("success", "Lançamento registrado.")?;

    Ok(redirect!(index))
}

pub async fn edit(Authenticated(user): Authenticated<User>, financial_entry: FinancialEntry) -> laravel::Result<Page> {
    user.reach(financial_entry.company_id).authorize()?;

    let (customers, suppliers) = parties(user.company_id).await?;

    Ok(inertia::render(
        "FinancialEntries/Form",
        props! { entry => financial_entry, customers, suppliers },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut financial_entry: FinancialEntry,
    Valid(input): Valid<EntryForm>,
) -> laravel::Result<Redirect> {
    user.reach(financial_entry.company_id).authorize()?;

    if financial_entry.sale_id.is_some() {
        return refuse_sale_entry();
    }

    update!(financial_entry { ..input }).await?;

    inertia::flash("success", "Lançamento atualizado.")?;

    Ok(redirect!(index))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    financial_entry: FinancialEntry,
) -> laravel::Result<Redirect> {
    user.reach(financial_entry.company_id).authorize()?;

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

async fn parties(company_id: u64) -> laravel::Result<(Vec<Customer>, Vec<Supplier>)> {
    let customers = Customer::query()
        .filter(Customer::company_id.eq(company_id))
        .order_by(Customer::name)
        .get()
        .await?;

    let suppliers = Supplier::query()
        .filter(Supplier::company_id.eq(company_id))
        .order_by(Supplier::name)
        .get()
        .await?;

    Ok((customers, suppliers))
}

async fn summary(company_id: u64, today: Date) -> laravel::Result<Summary> {
    let month_start = today.first_of_month();

    let total = async |condition| {
        Ok::<_, laravel::Error>(
            FinancialEntry::query()
                .filter(FinancialEntry::company_id.eq(company_id))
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
