use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    auto_renewals, companies, customers, dashboard, entry_payments, financial_entries, home, member_passwords,
    password_resets, passwords, products, registrations, sale_cancellations, sales, sessions, stock_movements,
    subscription_charges, subscriptions, suppliers, team_members,
};
use crate::http::middleware::read_only_when_blocked;

pub fn routes(route: &mut Router) {
    route.get("/", home::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/cadastro", registrations::create);
        route.post("/cadastro", registrations::store);
        route.get("/esqueci-a-senha", password_resets::create);
        route.post("/esqueci-a-senha", password_resets::store);
        route.get("/redefinir-senha/{token}", password_resets::edit);
        route.post("/redefinir-senha", password_resets::update);
    });

    route.middleware((Authenticate, read_only_when_blocked)).group(|route| {
        route.get("/painel", dashboard::show);
        route.post("/logout", sessions::destroy);

        route.get("/perfil/senha", passwords::edit);
        route.put("/perfil/senha", passwords::update);

        route.get("/empresa", companies::edit);
        route.put("/empresa", companies::update);
        route.delete("/empresa", companies::destroy);

        route.get("/assinatura", subscriptions::show);
        route.post("/assinatura/cobrancas", subscription_charges::store);
        route.get(
            "/assinatura/cobrancas/{subscription_charge}",
            subscription_charges::show,
        );
        route.delete("/assinatura/renovacao-automatica", auto_renewals::destroy);

        route.get("/equipe", team_members::index);
        route.get("/equipe/nova-pessoa", team_members::create);
        route.post("/equipe", team_members::store);
        route.delete("/equipe/{user}", team_members::destroy);
        route.get("/equipe/{user}/senha", member_passwords::edit);
        route.put("/equipe/{user}/senha", member_passwords::update);

        route.get("/clientes", customers::index);
        route.get("/clientes/novo", customers::create);
        route.post("/clientes", customers::store);
        route.get("/clientes/{customer}/editar", customers::edit);
        route.put("/clientes/{customer}", customers::update);
        route.delete("/clientes/{customer}", customers::destroy);

        route.get("/fornecedores", suppliers::index);
        route.get("/fornecedores/novo", suppliers::create);
        route.post("/fornecedores", suppliers::store);
        route.get("/fornecedores/{supplier}/editar", suppliers::edit);
        route.put("/fornecedores/{supplier}", suppliers::update);
        route.delete("/fornecedores/{supplier}", suppliers::destroy);

        route.get("/produtos", products::index);
        route.get("/produtos/novo", products::create);
        route.post("/produtos", products::store);
        route.get("/produtos/{product}/editar", products::edit);
        route.put("/produtos/{product}", products::update);
        route.delete("/produtos/{product}", products::destroy);

        route.get("/estoque", stock_movements::index);
        route.get("/estoque/movimentar", stock_movements::create);
        route.post("/estoque", stock_movements::store);

        route.get("/vendas", sales::index);
        route.get("/vendas/nova", sales::create);
        route.post("/vendas", sales::store);
        route.get("/vendas/{sale}", sales::show);
        route.post("/vendas/{sale}/cancelamento", sale_cancellations::store);

        route.get("/financeiro", financial_entries::index);
        route.get("/financeiro/novo", financial_entries::create);
        route.post("/financeiro", financial_entries::store);
        route.get("/financeiro/{financial_entry}/editar", financial_entries::edit);
        route.put("/financeiro/{financial_entry}", financial_entries::update);
        route.delete("/financeiro/{financial_entry}", financial_entries::destroy);
        route.post("/financeiro/{financial_entry}/pagamento", entry_payments::store);
        route.delete("/financeiro/{financial_entry}/pagamento", entry_payments::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
