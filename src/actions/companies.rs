use laravel::db;

use crate::models::{Company, Customer, FinancialEntry, Product, Sale, StockMovement, Supplier};

/// Deletes a company with everything it registered. Sales go first, taking their items
/// with them, because sale items and stock movements keep products from being deleted.
pub async fn close(company_id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        Sale::query().filter(Sale::company_id.eq(company_id)).delete().await?;
        StockMovement::query()
            .filter(StockMovement::company_id.eq(company_id))
            .delete()
            .await?;
        FinancialEntry::query()
            .filter(FinancialEntry::company_id.eq(company_id))
            .delete()
            .await?;
        Product::query()
            .filter(Product::company_id.eq(company_id))
            .delete()
            .await?;
        Customer::query()
            .filter(Customer::company_id.eq(company_id))
            .delete()
            .await?;
        Supplier::query()
            .filter(Supplier::company_id.eq(company_id))
            .delete()
            .await?;
        // Users go with the company through the cascade on users.company_id.
        Company::query().filter(Company::id.eq(company_id)).delete().await?;

        Ok(())
    })
    .await
}
