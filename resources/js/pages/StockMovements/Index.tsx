import { Link, router } from '@inertiajs/react';

import Badge from '../../components/Badge';
import EmptyRow from '../../components/EmptyRow';
import PageHeader from '../../components/PageHeader';
import Pagination from '../../components/Pagination';
import AppLayout from '../../layouts/AppLayout';
import { dateTime, money, movementKinds, quantity } from '../../lib/format';
import { button, table } from '../../lib/ui';
import type { Paginated, Product, StockMovement } from '../../types';

interface Props {
    movements: Paginated<StockMovement>;
    products: Product[];
    filters: { product_id: number | null };
}

export default function Index({ movements, products, filters }: Props) {
    function filter(productId: string) {
        router.get('/estoque', productId ? { product_id: productId } : {}, { preserveState: true });
    }

    return (
        <AppLayout title="Estoque">
            <PageHeader
                title="Movimentações de estoque"
                description="Entradas de mercadoria, saídas avulsas, ajustes de inventário e baixas por venda."
                actions={
                    <Link href="/estoque/movimentar" className={button.primary}>
                        Movimentar estoque
                    </Link>
                }
            />

            <select
                value={filters.product_id ?? ''}
                onChange={(event) => filter(event.target.value)}
                className="mb-4 w-full max-w-md rounded-md border border-zinc-300 px-3 py-2 text-sm shadow-sm"
            >
                <option value="">Todos os produtos</option>
                {products.map((product) => (
                    <option key={product.id} value={product.id}>
                        {product.name}
                    </option>
                ))}
            </select>

            <div className={table.wrapper}>
                <table className={table.table}>
                    <thead className={table.head}>
                        <tr>
                            <th className={table.th}>Data</th>
                            <th className={table.th}>Produto</th>
                            <th className={table.th}>Tipo</th>
                            <th className={`${table.th} text-right`}>Quantidade</th>
                            <th className={`${table.th} text-right`}>Custo unit.</th>
                            <th className={table.th}>Origem</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-zinc-100">
                        {movements.data.length === 0 && (
                            <EmptyRow columns={6} message="Nenhuma movimentação registrada." />
                        )}
                        {movements.data.map((movement) => {
                            const positive = Number(movement.quantity) >= 0;

                            return (
                                <tr key={movement.id} className={table.row}>
                                    <td className={`${table.td} whitespace-nowrap`}>{dateTime(movement.created_at)}</td>
                                    <td className={`${table.td} font-medium text-zinc-900`}>
                                        {movement.product?.name}
                                    </td>
                                    <td className={table.td}>
                                        <Badge tone={positive ? 'green' : 'amber'}>
                                            {movementKinds[movement.kind]}
                                        </Badge>
                                    </td>
                                    <td
                                        className={`${table.td} text-right tabular-nums ${positive ? 'text-emerald-700' : 'text-red-700'}`}
                                    >
                                        {positive ? '+' : ''}
                                        {quantity(movement.quantity, movement.product?.unit)}
                                    </td>
                                    <td className={`${table.td} text-right tabular-nums`}>
                                        {movement.unit_cost ? money(movement.unit_cost) : '—'}
                                    </td>
                                    <td className={table.td}>
                                        {movement.sale_id ? (
                                            <Link href={`/vendas/${movement.sale_id}`} className={button.link}>
                                                Venda #{movement.sale_id}
                                            </Link>
                                        ) : (
                                            (movement.supplier?.name ?? movement.notes ?? '—')
                                        )}
                                    </td>
                                </tr>
                            );
                        })}
                    </tbody>
                </table>
            </div>

            <Pagination page={movements} />
        </AppLayout>
    );
}
