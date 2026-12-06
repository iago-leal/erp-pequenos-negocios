import { Form, Link, router } from '@inertiajs/react';

import Badge from '../../components/Badge';
import EmptyRow from '../../components/EmptyRow';
import PageHeader from '../../components/PageHeader';
import Pagination from '../../components/Pagination';
import AppLayout from '../../layouts/AppLayout';
import { money, quantity } from '../../lib/format';
import { button, table } from '../../lib/ui';
import type { Paginated, Product } from '../../types';

interface Props {
    products: Paginated<Product>;
    filters: { search: string | null; low_stock: boolean };
}

export default function Index({ products, filters }: Props) {
    function destroy(product: Product) {
        if (confirm(`Excluir ${product.name}?`)) {
            router.delete(`/produtos/${product.id}`);
        }
    }

    return (
        <AppLayout title="Produtos">
            <PageHeader
                title="Produtos"
                actions={
                    <Link href="/produtos/novo" className={button.primary}>
                        Novo produto
                    </Link>
                }
            />

            <Form action="/produtos" method="get" className="mb-4 flex flex-wrap items-center gap-2">
                <input
                    name="search"
                    defaultValue={filters.search ?? ''}
                    placeholder="Buscar por nome ou código"
                    className="w-full max-w-md rounded-md border border-zinc-300 px-3 py-2 text-sm shadow-sm"
                />
                <label className="flex items-center gap-2 text-sm text-zinc-600">
                    <input
                        type="checkbox"
                        name="low_stock"
                        value="true"
                        defaultChecked={filters.low_stock}
                        className="rounded border-zinc-300"
                    />
                    Só estoque baixo
                </label>
                <button type="submit" className={button.secondary}>
                    Filtrar
                </button>
            </Form>

            <div className={table.wrapper}>
                <table className={table.table}>
                    <thead className={table.head}>
                        <tr>
                            <th className={table.th}>Produto</th>
                            <th className={table.th}>Código</th>
                            <th className={`${table.th} text-right`}>Preço</th>
                            <th className={`${table.th} text-right`}>Custo</th>
                            <th className={`${table.th} text-right`}>Estoque</th>
                            <th className={table.th} />
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-zinc-100">
                        {products.data.length === 0 && <EmptyRow columns={6} message="Nenhum produto encontrado." />}
                        {products.data.map((product) => {
                            const low = Number(product.stock) <= Number(product.min_stock);

                            return (
                                <tr key={product.id} className={table.row}>
                                    <td className={`${table.td} font-medium text-zinc-900`}>
                                        {product.name} {!product.active && <Badge tone="zinc">Inativo</Badge>}
                                    </td>
                                    <td className={table.td}>{product.sku ?? '—'}</td>
                                    <td className={`${table.td} text-right tabular-nums`}>{money(product.price)}</td>
                                    <td className={`${table.td} text-right tabular-nums`}>{money(product.cost)}</td>
                                    <td className={`${table.td} text-right tabular-nums`}>
                                        <span className={low && product.active ? 'font-semibold text-red-700' : ''}>
                                            {quantity(product.stock, product.unit)}
                                        </span>
                                    </td>
                                    <td className={`${table.td} text-right whitespace-nowrap`}>
                                        <Link href={`/estoque?product_id=${product.id}`} className={button.link}>
                                            Histórico
                                        </Link>
                                        <Link href={`/produtos/${product.id}/editar`} className={`${button.link} ml-4`}>
                                            Editar
                                        </Link>
                                        <button
                                            type="button"
                                            onClick={() => destroy(product)}
                                            className={`${button.linkDanger} ml-4`}
                                        >
                                            Excluir
                                        </button>
                                    </td>
                                </tr>
                            );
                        })}
                    </tbody>
                </table>
            </div>

            <Pagination page={products} />
        </AppLayout>
    );
}
