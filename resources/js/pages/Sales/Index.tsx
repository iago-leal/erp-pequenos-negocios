import { Form, Link } from '@inertiajs/react';

import Badge from '../../components/Badge';
import EmptyRow from '../../components/EmptyRow';
import PageHeader from '../../components/PageHeader';
import Pagination from '../../components/Pagination';
import AppLayout from '../../layouts/AppLayout';
import { date, money, paymentMethods, saleStatuses } from '../../lib/format';
import { button, table } from '../../lib/ui';
import type { Paginated, Sale, SaleStatus } from '../../types';

interface Props {
    sales: Paginated<Sale>;
    filters: { status: SaleStatus | null; from: string | null; to: string | null };
}

const control = 'rounded-md border border-zinc-300 px-3 py-2 text-sm shadow-sm';

export default function Index({ sales, filters }: Props) {
    return (
        <AppLayout title="Vendas">
            <PageHeader
                title="Vendas"
                actions={
                    <Link href="/vendas/nova" className={button.primary}>
                        Nova venda
                    </Link>
                }
            />

            <Form action="/vendas" method="get" className="mb-4 flex flex-wrap items-end gap-2">
                <label className="flex flex-col gap-1 text-xs text-zinc-500">
                    De
                    <input type="date" name="from" defaultValue={filters.from ?? ''} className={control} />
                </label>
                <label className="flex flex-col gap-1 text-xs text-zinc-500">
                    Até
                    <input type="date" name="to" defaultValue={filters.to ?? ''} className={control} />
                </label>
                <label className="flex flex-col gap-1 text-xs text-zinc-500">
                    Situação
                    <select name="status" defaultValue={filters.status ?? ''} className={control}>
                        <option value="">Todas</option>
                        <option value="completed">{saleStatuses.completed}</option>
                        <option value="cancelled">{saleStatuses.cancelled}</option>
                    </select>
                </label>
                <button type="submit" className={button.secondary}>
                    Filtrar
                </button>
            </Form>

            <div className={table.wrapper}>
                <table className={table.table}>
                    <thead className={table.head}>
                        <tr>
                            <th className={table.th}>Venda</th>
                            <th className={table.th}>Data</th>
                            <th className={table.th}>Cliente</th>
                            <th className={table.th}>Pagamento</th>
                            <th className={table.th}>Situação</th>
                            <th className={`${table.th} text-right`}>Total</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-zinc-100">
                        {sales.data.length === 0 && <EmptyRow columns={6} message="Nenhuma venda encontrada." />}
                        {sales.data.map((sale) => (
                            <tr key={sale.id} className={table.row}>
                                <td className={table.td}>
                                    <Link href={`/vendas/${sale.id}`} className={button.link}>
                                        #{sale.id}
                                    </Link>
                                </td>
                                <td className={table.td}>{date(sale.sold_on)}</td>
                                <td className={table.td}>{sale.customer?.name ?? 'Consumidor final'}</td>
                                <td className={table.td}>{paymentMethods[sale.payment_method]}</td>
                                <td className={table.td}>
                                    <Badge tone={sale.status === 'completed' ? 'green' : 'red'}>
                                        {saleStatuses[sale.status]}
                                    </Badge>
                                </td>
                                <td className={`${table.td} text-right font-medium tabular-nums`}>
                                    {money(sale.total)}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>

            <Pagination page={sales} />
        </AppLayout>
    );
}
