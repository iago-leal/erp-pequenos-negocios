import { Form as InertiaForm, Link } from '@inertiajs/react';

import { Input } from '../../components/Field';
import PageHeader from '../../components/PageHeader';
import AppLayout from '../../layouts/AppLayout';
import { quantity } from '../../lib/format';
import { button, card } from '../../lib/ui';
import type { Product } from '../../types';

export default function Form({ product }: { product?: Product }) {
    const title = product ? 'Editar produto' : 'Novo produto';

    return (
        <AppLayout title={title}>
            <PageHeader
                title={title}
                description={
                    product
                        ? `Estoque atual: ${quantity(product.stock, product.unit)}. Para alterá-lo, use a tela de estoque.`
                        : undefined
                }
            />

            <InertiaForm
                action={product ? `/produtos/${product.id}` : '/produtos'}
                method={product ? 'put' : 'post'}
                className={`${card} grid gap-4 p-6 sm:grid-cols-3`}
            >
                {({ errors, processing }) => (
                    <>
                        <Input
                            label="Nome"
                            name="name"
                            defaultValue={product?.name}
                            required
                            error={errors.name}
                            className="sm:col-span-2"
                        />
                        <Input label="Código (SKU)" name="sku" defaultValue={product?.sku ?? ''} error={errors.sku} />
                        <Input
                            label="Unidade"
                            name="unit"
                            defaultValue={product?.unit ?? 'UN'}
                            required
                            error={errors.unit}
                            hint="UN, KG, CX, L…"
                        />
                        <Input
                            label="Preço de venda (R$)"
                            name="price"
                            type="number"
                            step="0.01"
                            min="0"
                            defaultValue={product?.price}
                            required
                            error={errors.price}
                        />
                        <Input
                            label="Custo (R$)"
                            name="cost"
                            type="number"
                            step="0.01"
                            min="0"
                            defaultValue={product?.cost ?? '0'}
                            error={errors.cost}
                        />
                        <Input
                            label="Estoque mínimo"
                            name="min_stock"
                            type="number"
                            step="0.001"
                            min="0"
                            defaultValue={product?.min_stock ?? '0'}
                            error={errors.min_stock}
                            hint="Abaixo disso, o produto aparece como estoque baixo."
                        />
                        <label className="flex items-center gap-2 self-center text-sm text-zinc-700">
                            <input
                                type="checkbox"
                                name="active"
                                value="1"
                                defaultChecked={product?.active ?? true}
                                className="rounded border-zinc-300"
                            />
                            Produto ativo
                        </label>
                        <div className="flex gap-2 sm:col-span-3">
                            <button type="submit" disabled={processing} className={button.primary}>
                                Salvar
                            </button>
                            <Link href="/produtos" className={button.secondary}>
                                Cancelar
                            </Link>
                        </div>
                    </>
                )}
            </InertiaForm>
        </AppLayout>
    );
}
