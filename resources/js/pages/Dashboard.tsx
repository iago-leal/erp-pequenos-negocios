import { Link } from '@inertiajs/react';

import Badge from '../components/Badge';
import PageHeader from '../components/PageHeader';
import StatCard from '../components/StatCard';
import AppLayout from '../layouts/AppLayout';
import { date, entryKinds, money, quantity, saleStatuses } from '../lib/format';
import { button, card } from '../lib/ui';
import type { FinancialEntry, Product, Sale } from '../types';

interface Props {
    sales_today: string;
    sales_today_count: number;
    sales_month: string;
    receivable_open: string;
    payable_open: string;
    overdue: FinancialEntry[];
    low_stock: Product[];
    recent_sales: Sale[];
}

export default function Dashboard(props: Props) {
    return (
        <AppLayout title="Painel">
            <PageHeader
                title="Painel"
                description="Resumo do dia e pontos de atenção."
                actions={
                    <>
                        <Link href="/vendas/nova" className={button.primary}>
                            Nova venda
                        </Link>
                        <Link href="/estoque/movimentar" className={button.secondary}>
                            Movimentar estoque
                        </Link>
                    </>
                }
            />

            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                <StatCard
                    label="Vendas hoje"
                    value={money(props.sales_today)}
                    detail={`${props.sales_today_count} venda(s)`}
                />
                <StatCard label="Vendas no mês" value={money(props.sales_month)} />
                <StatCard label="A receber em aberto" value={money(props.receivable_open)} tone="positive" />
                <StatCard label="A pagar em aberto" value={money(props.payable_open)} tone="negative" />
            </div>

            <div className="mt-6 grid gap-6 lg:grid-cols-2">
                <section className={card}>
                    <header className="flex items-center justify-between border-b border-zinc-200 px-4 py-3">
                        <h2 className="font-semibold">Contas vencidas</h2>
                        <Link href="/financeiro?status=overdue" className={button.link}>
                            Ver todas
                        </Link>
                    </header>
                    <ul className="divide-y divide-zinc-100">
                        {props.overdue.length === 0 && (
                            <li className="px-4 py-6 text-sm text-zinc-500">Nenhuma conta vencida.</li>
                        )}
                        {props.overdue.map((entry) => (
                            <li key={entry.id} className="flex items-center justify-between gap-3 px-4 py-3 text-sm">
                                <div>
                                    <p className="font-medium">{entry.description}</p>
                                    <p className="text-xs text-zinc-500">
                                        {entryKinds[entry.kind]} · venceu em {date(entry.due_on)}
                                        {(entry.customer ?? entry.supplier) &&
                                            ` · ${(entry.customer ?? entry.supplier)?.name}`}
                                    </p>
                                </div>
                                <span
                                    className={`tabular-nums font-medium ${entry.kind === 'receivable' ? 'text-emerald-700' : 'text-red-700'}`}
                                >
                                    {money(entry.amount)}
                                </span>
                            </li>
                        ))}
                    </ul>
                </section>

                <section className={card}>
                    <header className="flex items-center justify-between border-b border-zinc-200 px-4 py-3">
                        <h2 className="font-semibold">Estoque baixo</h2>
                        <Link href="/produtos?low_stock=true" className={button.link}>
                            Ver todos
                        </Link>
                    </header>
                    <ul className="divide-y divide-zinc-100">
                        {props.low_stock.length === 0 && (
                            <li className="px-4 py-6 text-sm text-zinc-500">Nenhum produto abaixo do mínimo.</li>
                        )}
                        {props.low_stock.map((product) => (
                            <li key={product.id} className="flex items-center justify-between gap-3 px-4 py-3 text-sm">
                                <Link href={`/produtos/${product.id}/editar`} className="font-medium hover:underline">
                                    {product.name}
                                </Link>
                                <span className="text-xs text-zinc-500">
                                    {quantity(product.stock, product.unit)} (mín. {quantity(product.min_stock)})
                                </span>
                            </li>
                        ))}
                    </ul>
                </section>
            </div>

            <section className={`${card} mt-6`}>
                <header className="flex items-center justify-between border-b border-zinc-200 px-4 py-3">
                    <h2 className="font-semibold">Últimas vendas</h2>
                    <Link href="/vendas" className={button.link}>
                        Ver todas
                    </Link>
                </header>
                <ul className="divide-y divide-zinc-100">
                    {props.recent_sales.length === 0 && (
                        <li className="px-4 py-6 text-sm text-zinc-500">Nenhuma venda registrada.</li>
                    )}
                    {props.recent_sales.map((sale) => (
                        <li key={sale.id}>
                            <Link
                                href={`/vendas/${sale.id}`}
                                className="flex items-center justify-between gap-3 px-4 py-3 text-sm hover:bg-zinc-50"
                            >
                                <span>
                                    <span className="font-medium">Venda #{sale.id}</span>
                                    <span className="text-zinc-500">
                                        {' '}
                                        · {sale.customer?.name ?? 'Consumidor final'} · {date(sale.sold_on)}
                                    </span>
                                </span>
                                <span className="flex items-center gap-3">
                                    {sale.status === 'cancelled' && <Badge tone="red">{saleStatuses.cancelled}</Badge>}
                                    <span className="font-medium tabular-nums">{money(sale.total)}</span>
                                </span>
                            </Link>
                        </li>
                    ))}
                </ul>
            </section>
        </AppLayout>
    );
}
