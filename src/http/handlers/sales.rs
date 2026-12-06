use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{Rule, Rules, ValidatesRequest, invalid};
use serde::Serialize;

use crate::actions::sales::{self, NewSale, NewSaleItem};
use crate::models::{Customer, FinancialEntry, PaymentMethod, Product, Sale, SaleItem, SaleStatus, User};
use crate::support;

#[laravel::query]
#[derive(Serialize)]
pub struct SaleFilters {
    pub status: Option<SaleStatus>,
    pub from: Option<Date>,
    pub to: Option<Date>,
}

#[laravel::input]
pub struct SaleForm {
    pub customer_id: Option<u64>,
    #[validate(invalid = "Escolha a forma de pagamento.")]
    pub payment_method: PaymentMethod,
    #[validate(min_value(0).message("O desconto não pode ser negativo."))]
    pub discount: Option<Decimal>,
    pub due_on: Option<Date>,
    #[validate(max_length(2000).message("Use no máximo :max caracteres."))]
    pub notes: Option<String>,
    #[validate(
        required.message("Adicione ao menos um item."),
        max_items(100).message("Uma venda aceita no máximo :max itens.")
    )]
    pub items: Vec<SaleItemForm>,
}

#[laravel::input]
pub struct SaleItemForm {
    #[validate(required.message("Escolha o produto."))]
    pub product_id: u64,
    #[validate(
        required.message("Informe a quantidade."),
        min_value(0.001).message("A quantidade deve ser maior que zero.")
    )]
    pub quantity: Decimal,
    #[validate(
        required.message("Informe o preço."),
        min_value(0).message("O preço não pode ser negativo.")
    )]
    pub unit_price: Decimal,
}

impl ValidatesRequest for SaleForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let company = support::company_id(request).await?;

        Ok(rules.field(
            "customer_id",
            [Rule::exists(Customer::id)
                .filter(Customer::company_id.eq(company))
                .message("Cliente não encontrado.")],
        ))
    }
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<SaleFilters>,
) -> laravel::Result<Page> {
    let sales = Sale::query()
        .filter(Sale::company_id.eq(user.company_id))
        .filter(filters.status.map(|status| Sale::status.eq(status)))
        .filter(filters.from.map(|from| Sale::sold_on.ge(from)))
        .filter(filters.to.map(|to| Sale::sold_on.le(to)))
        .with(Sale::customer)
        .order_by(Sale::sold_on.desc())
        .order_by(Sale::id.desc())
        .paginate(20)
        .await?
        .appends(&filters);

    Ok(inertia::render("Sales/Index", props! { sales, filters }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let customers = Customer::query()
        .filter(Customer::company_id.eq(user.company_id))
        .order_by(Customer::name)
        .get()
        .await?;

    let products = Product::query()
        .filter(Product::company_id.eq(user.company_id) & Product::active.eq(true))
        .order_by(Product::name)
        .get()
        .await?;

    Ok(inertia::render("Sales/Create", props! { customers, products }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<SaleForm>,
) -> laravel::Result<Redirect> {
    if form.payment_method == PaymentMethod::StoreCredit && form.customer_id.is_none() {
        invalid!(customer_id => "Vendas fiado exigem um cliente.");
    }

    let sale = sales::register(
        NewSale {
            company_id: user.company_id,
            customer_id: form.customer_id,
            payment_method: form.payment_method,
            discount: form.discount.unwrap_or_default(),
            due_on: form.due_on,
            notes: form.notes,
            items: form
                .items
                .into_iter()
                .map(|item| NewSaleItem {
                    product_id: item.product_id,
                    quantity: item.quantity,
                    unit_price: item.unit_price,
                })
                .collect(),
        },
        support::today()?,
    )
    .await?;

    inertia::flash("success", format!("Venda #{} registrada.", sale.id))?;

    Ok(redirect!(show, &sale))
}

pub async fn show(Authenticated(user): Authenticated<User>, sale: Sale) -> laravel::Result<Page> {
    user.reach(sale.company_id).authorize()?;

    let sale = Sale::query()
        .with((Sale::customer, Sale::items.with(SaleItem::product)))
        .find_or_fail(sale.id)
        .await?;

    let entries = FinancialEntry::query()
        .filter(FinancialEntry::sale_id.eq(sale.id))
        .order_by(FinancialEntry::due_on)
        .get()
        .await?;

    Ok(inertia::render("Sales/Show", props! { sale, entries }))
}
