import { Link, router, usePage } from '@inertiajs/react';

import Badge from '../../components/Badge';
import PageHeader from '../../components/PageHeader';
import AppLayout from '../../layouts/AppLayout';
import { date, money, paymentMethods, quantity, saleStatuses } from '../../lib/format';
import { button, card, table } from '../../lib/ui';
import type { FinancialEntry, Sale } from '../../types';

export default function Show({ sale, entries }: { sale: Sale; entries: FinancialEntry[] }) {
    const { errors } = usePage().props;

    function cancel() {
        if (confirm('Cancelar esta venda? Os itens voltam ao estoque e a conta a receber é removida.')) {
            router.post(`/vendas/${sale.id}/cancelamento`);
        }
    }

    return (
        <AppLayout title={`Venda #${sale.id}`}>
            <PageHeader
                title={`Venda #${sale.id}`}
                description={`${date(sale.sold_on)} · ${sale.customer?.name ?? 'Consumidor final'} · ${paymentMethods[sale.payment_method]}`}
                actions={
                    <>
                        <Link href="/vendas" className={button.secondary}>
                            Voltar
                        </Link>
                        {sale.status === 'completed' && (
                            <button type="button" onClick={cancel} className={button.danger}>
                                Cancelar venda
                            </button>
                        )}
                    </>
                }
            />

            {errors.sale && (
                <div className="mb-4 rounded-md border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700">
                    {errors.sale}
                </div>
            )}

            <div className="mb-4">
                <Badge tone={sale.status === 'completed' ? 'green' : 'red'}>{saleStatuses[sale.status]}</Badge>
            </div>

            <div className={table.wrapper}>
                <table className={table.table}>
                    <thead className={table.head}>
                        <tr>
                            <th className={table.th}>Produto</th>
                            <th className={`${table.th} text-right`}>Quantidade</th>
                            <th className={`${table.th} text-right`}>Preço unit.</th>
                            <th className={`${table.th} text-right`}>Total</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-zinc-100">
                        {sale.items?.map((item) => (
                            <tr key={item.id}>
                                <td className={`${table.td} font-medium text-zinc-900`}>{item.product?.name}</td>
                                <td className={`${table.td} text-right tabular-nums`}>
                                    {quantity(item.quantity, item.product?.unit)}
                                </td>
                                <td className={`${table.td} text-right tabular-nums`}>{money(item.unit_price)}</td>
                                <td className={`${table.td} text-right tabular-nums`}>{money(item.total)}</td>
                            </tr>
                        ))}
                    </tbody>
                    <tfoot className="text-sm">
                        <tr>
                            <td colSpan={3} className="px-4 py-2 text-right text-zinc-500">
                                Subtotal
                            </td>
                            <td className="px-4 py-2 text-right tabular-nums">{money(sale.subtotal)}</td>
                        </tr>
                        <tr>
                            <td colSpan={3} className="px-4 py-2 text-right text-zinc-500">
                                Desconto
                            </td>
                            <td className="px-4 py-2 text-right tabular-nums">− {money(sale.discount)}</td>
                        </tr>
                        <tr className="text-base font-semibold">
                            <td colSpan={3} className="px-4 py-2 text-right">
                                Total
                            </td>
                            <td className="px-4 py-2 text-right tabular-nums">{money(sale.total)}</td>
                        </tr>
                    </tfoot>
                </table>
            </div>

            {sale.notes && <p className={`${card} mt-4 p-4 text-sm text-zinc-600`}>{sale.notes}</p>}

            <section className={`${card} mt-6`}>
                <h2 className="border-b border-zinc-200 px-4 py-3 font-semibold">Recebimento</h2>
                <ul className="divide-y divide-zinc-100">
                    {entries.length === 0 && <li className="px-4 py-4 text-sm text-zinc-500">Sem lançamentos.</li>}
                    {entries.map((entry) => (
                        <li key={entry.id} className="flex items-center justify-between px-4 py-3 text-sm">
                            <span>
                                Vencimento {date(entry.due_on)} ·{' '}
                                {entry.paid_on ? (
                                    <Badge tone="green">Recebido em {date(entry.paid_on)}</Badge>
                                ) : (
                                    <Badge tone="amber">Em aberto</Badge>
                                )}
                            </span>
                            <span className="font-medium tabular-nums">{money(entry.amount)}</span>
                        </li>
                    ))}
                </ul>
            </section>
        </AppLayout>
    );
}
