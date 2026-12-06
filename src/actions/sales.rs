use std::collections::HashMap;

use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use laravel::validation::{InvalidInput, invalid};

use crate::actions::stock::{self, Movement};
use crate::models::{EntryKind, FinancialEntry, MovementKind, PaymentMethod, Product, Sale, SaleStatus};

pub struct NewSale {
    pub company_id: u64,
    pub customer_id: Option<u64>,
    pub payment_method: PaymentMethod,
    pub discount: Decimal,
    pub due_on: Option<Date>,
    pub notes: Option<String>,
    pub items: Vec<NewSaleItem>,
}

pub struct NewSaleItem {
    pub product_id: u64,
    pub quantity: Decimal,
    pub unit_price: Decimal,
}

impl NewSaleItem {
    fn total(&self) -> Decimal {
        (&self.quantity * &self.unit_price).round(2)
    }
}

pub async fn register(sale: NewSale, today: Date) -> laravel::Result<Sale> {
    db::transaction(async |_| {
        ensure_stock_is_available(sale.company_id, &sale.items).await?;

        let subtotal: Decimal = sale.items.iter().map(NewSaleItem::total).sum();

        if sale.discount > subtotal {
            invalid!(discount => "O desconto não pode ser maior que o subtotal da venda.");
        }

        let total = &subtotal - &sale.discount;

        let created = create!(Sale {
            company_id: sale.company_id,
            customer_id: sale.customer_id,
            sold_on: today,
            subtotal,
            discount: sale.discount.clone(),
            total: total.clone(),
            payment_method: sale.payment_method,
            notes: sale.notes.clone(),
        })
        .await?;

        for item in &sale.items {
            create!(created.items() {
                product_id: item.product_id,
                quantity: item.quantity.clone(),
                unit_price: item.unit_price.clone(),
                total: item.total(),
            })
            .await?;

            stock::record(Movement {
                sale_id: Some(created.id),
                ..Movement::new(sale.company_id, item.product_id, MovementKind::Sale, -&item.quantity)
            })
            .await?;
        }

        create!(FinancialEntry {
            company_id: sale.company_id,
            kind: EntryKind::Receivable,
            description: format!("Venda #{}", created.id),
            amount: total,
            due_on: sale.due_on.unwrap_or(today),
            paid_on: sale.payment_method.is_paid_on_sale().then_some(today),
            customer_id: sale.customer_id,
            sale_id: created.id,
        })
        .await?;

        Ok(created)
    })
    .await
}

pub async fn cancel(mut sale: Sale) -> laravel::Result<Sale> {
    db::transaction(async |_| {
        if sale.is_cancelled() {
            invalid!(sale => "Esta venda já foi cancelada.");
        }

        let entries = FinancialEntry::query()
            .filter(FinancialEntry::sale_id.eq(sale.id))
            .get()
            .await?;

        if entries.iter().any(FinancialEntry::is_paid) {
            invalid!(sale => "Esta venda já foi recebida. Estorne o recebimento no financeiro antes de cancelá-la.");
        }

        for item in sale.items().get().await? {
            stock::record(Movement {
                sale_id: Some(sale.id),
                ..Movement::new(
                    sale.company_id,
                    item.product_id,
                    MovementKind::SaleCancellation,
                    item.quantity,
                )
            })
            .await?;
        }

        FinancialEntry::query()
            .filter(FinancialEntry::sale_id.eq(sale.id))
            .delete()
            .await?;

        update!(sale {
            status: SaleStatus::Cancelled
        })
        .await?;

        Ok(sale)
    })
    .await
}

async fn ensure_stock_is_available(company_id: u64, items: &[NewSaleItem]) -> laravel::Result<()> {
    let ids: Vec<u64> = items.iter().map(|item| item.product_id).collect();

    let products: HashMap<u64, Product> = Product::query()
        .filter(Product::company_id.eq(company_id) & Product::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|product| (product.id, product))
        .collect();

    let mut requested: HashMap<u64, Decimal> = HashMap::new();
    let mut errors = InvalidInput::new();

    for (index, item) in items.iter().enumerate() {
        let Some(product) = products.get(&item.product_id) else {
            errors.add(format!("items.{index}.product_id"), "Produto não encontrado.");
            continue;
        };

        if !product.active {
            errors.add(format!("items.{index}.product_id"), "Este produto está inativo.");
            continue;
        }

        let total = requested.entry(product.id).or_default();
        *total += item.quantity.clone();

        if *total > product.stock {
            errors.add(
                format!("items.{index}.quantity"),
                format!(
                    "Estoque insuficiente: restam {} {}.",
                    product.stock.normalized(),
                    product.unit
                ),
            );
        }
    }

    if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
}
