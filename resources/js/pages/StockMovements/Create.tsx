import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import { Input, Select } from '../../components/Field';
import PageHeader from '../../components/PageHeader';
import AppLayout from '../../layouts/AppLayout';
import { quantity } from '../../lib/format';
import { button, card } from '../../lib/ui';
import type { Contact, Product } from '../../types';

type Kind = 'entry' | 'exit' | 'adjustment';

const kinds: { value: Kind; label: string; description: string }[] = [
    { value: 'entry', label: 'Entrada', description: 'Chegada de mercadoria comprada.' },
    { value: 'exit', label: 'Saída', description: 'Perda, consumo interno ou devolução.' },
    { value: 'adjustment', label: 'Ajuste de inventário', description: 'Informe a quantidade contada na prateleira.' },
];

export default function Create({ products, suppliers }: { products: Product[]; suppliers: Contact[] }) {
    const [kind, setKind] = useState<Kind>('entry');
    const [productId, setProductId] = useState('');
    const product = products.find((item) => String(item.id) === productId);

    return (
        <AppLayout title="Movimentar estoque">
            <PageHeader title="Movimentar estoque" />

            <Form action="/estoque" method="post" className={`${card} grid gap-4 p-6 sm:grid-cols-2`}>
                {({ errors, processing }) => (
                    <>
                        <fieldset className="sm:col-span-2">
                            <legend className="mb-2 text-sm font-medium text-zinc-700">Tipo de movimentação</legend>
                            <div className="grid gap-2 sm:grid-cols-3">
                                {kinds.map((option) => (
                                    <label
                                        key={option.value}
                                        className={`cursor-pointer rounded-md border p-3 text-sm ${kind === option.value ? 'border-emerald-600 bg-emerald-50' : 'border-zinc-200'}`}
                                    >
                                        <input
                                            type="radio"
                                            name="kind"
                                            value={option.value}
                                            checked={kind === option.value}
                                            onChange={() => setKind(option.value)}
                                            className="sr-only"
                                        />
                                        <span className="block font-medium">{option.label}</span>
                                        <span className="text-xs text-zinc-500">{option.description}</span>
                                    </label>
                                ))}
                            </div>
                            {errors.kind && <p className="mt-1 text-xs text-red-600">{errors.kind}</p>}
                        </fieldset>

                        <Select
                            label="Produto"
                            name="product_id"
                            value={productId}
                            onChange={(event) => setProductId(event.target.value)}
                            required
                            error={errors.product_id}
                            hint={product ? `Estoque atual: ${quantity(product.stock, product.unit)}` : undefined}
                        >
                            <option value="">Selecione…</option>
                            {products.map((item) => (
                                <option key={item.id} value={item.id}>
                                    {item.name}
                                </option>
                            ))}
                        </Select>

                        <Input
                            label={kind === 'adjustment' ? 'Quantidade contada' : 'Quantidade'}
                            name="quantity"
                            type="number"
                            step="0.001"
                            min="0"
                            required
                            error={errors.quantity}
                        />

                        {kind === 'entry' && (
                            <>
                                <Select label="Fornecedor" name="supplier_id" error={errors.supplier_id}>
                                    <option value="">Sem fornecedor</option>
                                    {suppliers.map((supplier) => (
                                        <option key={supplier.id} value={supplier.id}>
                                            {supplier.name}
                                        </option>
                                    ))}
                                </Select>
                                <Input
                                    label="Custo unitário (R$)"
                                    name="unit_cost"
                                    type="number"
                                    step="0.01"
                                    min="0"
                                    error={errors.unit_cost}
                                    hint="Atualiza o custo do produto."
                                />
                                <Input
                                    label="Vencimento da conta a pagar"
                                    name="payable_due_on"
                                    type="date"
                                    error={errors.payable_due_on}
                                    hint="Opcional. Lança a compra no financeiro."
                                />
                            </>
                        )}

                        <Input
                            label="Observação"
                            name="notes"
                            error={errors.notes}
                            className={kind === 'entry' ? '' : 'sm:col-span-2'}
                        />

                        <div className="flex gap-2 sm:col-span-2">
                            <button type="submit" disabled={processing} className={button.primary}>
                                Registrar
                            </button>
                            <Link href="/estoque" className={button.secondary}>
                                Cancelar
                            </Link>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
