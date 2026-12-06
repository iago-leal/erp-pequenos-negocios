import { Form, Link, router } from '@inertiajs/react';

import Badge from '../../components/Badge';
import EmptyRow from '../../components/EmptyRow';
import PageHeader from '../../components/PageHeader';
import Pagination from '../../components/Pagination';
import StatCard from '../../components/StatCard';
import AppLayout from '../../layouts/AppLayout';
import { date, entryKinds, money } from '../../lib/format';
import { button, table } from '../../lib/ui';
import type { EntryKind, FinancialEntry, Paginated } from '../../types';

interface Summary {
    receivable_open: string;
    receivable_overdue: string;
    payable_open: string;
    payable_overdue: string;
    received_this_month: string;
    paid_this_month: string;
}

interface Props {
    entries: Paginated<FinancialEntry>;
    summary: Summary;
    filters: { kind: EntryKind | null; status: string | null; from: string | null; to: string | null };
    today: string;
}

const control = 'rounded-md border border-zinc-300 px-3 py-2 text-sm shadow-sm';

function Status({ entry, today }: { entry: FinancialEntry; today: string }) {
    if (entry.paid_on) {
        return (
            <Badge tone="green">
                {entry.kind === 'receivable' ? 'Recebido' : 'Pago'} em {date(entry.paid_on)}
            </Badge>
        );
    }

    return entry.due_on < today ? <Badge tone="red">Vencido</Badge> : <Badge tone="amber">Em aberto</Badge>;
}

export default function Index({ entries, summary, filters, today }: Props) {
    function pay(entry: FinancialEntry) {
        router.post(`/financeiro/${entry.id}/pagamento`, {}, { preserveScroll: true });
    }

    function reverse(entry: FinancialEntry) {
        if (confirm('Estornar este pagamento?')) {
            router.delete(`/financeiro/${entry.id}/pagamento`, { preserveScroll: true });
        }
    }

    function destroy(entry: FinancialEntry) {
        if (confirm(`Excluir o lançamento "${entry.description}"?`)) {
            router.delete(`/financeiro/${entry.id}`);
        }
    }

    return (
        <AppLayout title="Financeiro">
            <PageHeader
                title="Financeiro"
                description="Contas a pagar e a receber."
                actions={
                    <Link href="/financeiro/novo" className={button.primary}>
                        Novo lançamento
                    </Link>
                }
            />

            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                <StatCard
                    label="A receber em aberto"
                    value={money(summary.receivable_open)}
                    detail={`Vencido: ${money(summary.receivable_overdue)}`}
                    tone="positive"
                />
                <StatCard
                    label="A pagar em aberto"
                    value={money(summary.payable_open)}
                    detail={`Vencido: ${money(summary.payable_overdue)}`}
                    tone="negative"
                />
                <StatCard
                    label="Saldo realizado no mês"
                    value={money(Number(summary.received_this_month) - Number(summary.paid_this_month))}
                    detail={`Entradas ${money(summary.received_this_month)} · Saídas ${money(summary.paid_this_month)}`}
                />
            </div>

            <Form action="/financeiro" method="get" className="mt-6 mb-4 flex flex-wrap items-end gap-2">
                <label className="flex flex-col gap-1 text-xs text-zinc-500">
                    Tipo
                    <select name="kind" defaultValue={filters.kind ?? ''} className={control}>
                        <option value="">Todos</option>
                        <option value="receivable">{entryKinds.receivable}</option>
                        <option value="payable">{entryKinds.payable}</option>
                    </select>
                </label>
                <label className="flex flex-col gap-1 text-xs text-zinc-500">
                    Situação
                    <select name="status" defaultValue={filters.status ?? ''} className={control}>
                        <option value="">Todas</option>
                        <option value="open">Em aberto</option>
                        <option value="overdue">Vencidas</option>
                        <option value="paid">Quitadas</option>
                    </select>
                </label>
                <label className="flex flex-col gap-1 text-xs text-zinc-500">
                    Vencimento de
                    <input type="date" name="from" defaultValue={filters.from ?? ''} className={control} />
                </label>
                <label className="flex flex-col gap-1 text-xs text-zinc-500">
                    até
                    <input type="date" name="to" defaultValue={filters.to ?? ''} className={control} />
                </label>
                <button type="submit" className={button.secondary}>
                    Filtrar
                </button>
            </Form>

            <div className={table.wrapper}>
                <table className={table.table}>
                    <thead className={table.head}>
                        <tr>
                            <th className={table.th}>Vencimento</th>
                            <th className={table.th}>Descrição</th>
                            <th className={table.th}>Tipo</th>
                            <th className={table.th}>Situação</th>
                            <th className={`${table.th} text-right`}>Valor</th>
                            <th className={table.th} />
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-zinc-100">
                        {entries.data.length === 0 && <EmptyRow columns={6} message="Nenhum lançamento encontrado." />}
                        {entries.data.map((entry) => (
                            <tr key={entry.id} className={table.row}>
                                <td className={`${table.td} whitespace-nowrap`}>{date(entry.due_on)}</td>
                                <td className={table.td}>
                                    <p className="font-medium text-zinc-900">
                                        {entry.sale_id ? (
                                            <Link href={`/vendas/${entry.sale_id}`} className="hover:underline">
                                                {entry.description}
                                            </Link>
                                        ) : (
                                            entry.description
                                        )}
                                    </p>
                                    {(entry.customer ?? entry.supplier) && (
                                        <p className="text-xs text-zinc-500">
                                            {(entry.customer ?? entry.supplier)?.name}
                                        </p>
                                    )}
                                </td>
                                <td className={table.td}>{entryKinds[entry.kind]}</td>
                                <td className={table.td}>
                                    <Status entry={entry} today={today} />
                                </td>
                                <td
                                    className={`${table.td} text-right font-medium tabular-nums ${entry.kind === 'receivable' ? 'text-emerald-700' : 'text-red-700'}`}
                                >
                                    {money(entry.amount)}
                                </td>
                                <td className={`${table.td} text-right whitespace-nowrap`}>
                                    {entry.paid_on ? (
                                        <button type="button" onClick={() => reverse(entry)} className={button.link}>
                                            Estornar
                                        </button>
                                    ) : (
                                        <button type="button" onClick={() => pay(entry)} className={button.link}>
                                            {entry.kind === 'receivable' ? 'Receber' : 'Pagar'}
                                        </button>
                                    )}
                                    {!entry.sale_id && (
                                        <>
                                            <Link
                                                href={`/financeiro/${entry.id}/editar`}
                                                className={`${button.link} ml-4`}
                                            >
                                                Editar
                                            </Link>
                                            <button
                                                type="button"
                                                onClick={() => destroy(entry)}
                                                className={`${button.linkDanger} ml-4`}
                                            >
                                                Excluir
                                            </button>
                                        </>
                                    )}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>

            <Pagination page={entries} />
        </AppLayout>
    );
}
