use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;

use crate::models::{EntryKind, FinancialEntry, Product, Sale, SaleStatus, User};
use crate::support;

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let company = user.company_id;
    let today = support::today()?;
    let month_start = today.first_of_month();
    let completed = Sale::company_id.eq(company) & Sale::status.eq(SaleStatus::Completed);

    let sales_today: Decimal = Sale::query()
        .filter(completed.clone() & Sale::sold_on.eq(today))
        .sum::<Decimal>(Sale::total)
        .await?
        .unwrap_or_default();

    let sales_today_count = Sale::query()
        .filter(completed.clone() & Sale::sold_on.eq(today))
        .count()
        .await?;

    let sales_month: Decimal = Sale::query()
        .filter(completed & Sale::sold_on.ge(month_start))
        .sum::<Decimal>(Sale::total)
        .await?
        .unwrap_or_default();

    let receivable_open = open_total(company, EntryKind::Receivable).await?;
    let payable_open = open_total(company, EntryKind::Payable).await?;

    let overdue = FinancialEntry::query()
        .filter(FinancialEntry::company_id.eq(company) & FinancialEntry::is_overdue(today))
        .with((FinancialEntry::customer, FinancialEntry::supplier))
        .order_by(FinancialEntry::due_on)
        .limit(10)
        .get()
        .await?;

    let low_stock = Product::query()
        .filter(Product::company_id.eq(company) & Product::is_low_on_stock())
        .order_by(Product::name)
        .limit(10)
        .get()
        .await?;

    let recent_sales = Sale::query()
        .filter(Sale::company_id.eq(company))
        .with(Sale::customer)
        .latest(Sale::created_at)
        .order_by(Sale::id.desc())
        .limit(5)
        .get()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            sales_today,
            sales_today_count,
            sales_month,
            receivable_open,
            payable_open,
            overdue,
            low_stock,
            recent_sales,
        },
    ))
}

async fn open_total(company_id: u64, kind: EntryKind) -> laravel::Result<Decimal> {
    Ok(FinancialEntry::query()
        .filter(FinancialEntry::company_id.eq(company_id) & FinancialEntry::kind.eq(kind) & FinancialEntry::is_open())
        .sum::<Decimal>(FinancialEntry::amount)
        .await?
        .unwrap_or_default())
}
