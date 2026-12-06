import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import { Input, Select, Textarea } from '../../components/Field';
import PageHeader from '../../components/PageHeader';
import AppLayout from '../../layouts/AppLayout';
import { money, paidOnSale, paymentMethods, quantity } from '../../lib/format';
import { button, card } from '../../lib/ui';
import type { Contact, PaymentMethod, Product } from '../../types';

interface Line {
    key: number;
    productId: string;
    quantity: string;
    unitPrice: string;
}

let nextKey = 1;

function emptyLine(): Line {
    return { key: nextKey++, productId: '', quantity: '1', unitPrice: '' };
}

function lineTotal(line: Line): number {
    return Math.round(Number(line.quantity || 0) * Number(line.unitPrice || 0) * 100) / 100;
}

const control =
    'block w-full rounded-md border border-zinc-300 bg-white px-3 py-2 text-sm shadow-sm focus:border-emerald-600 focus:outline-none aria-invalid:border-red-500';

export default function Create({ customers, products }: { customers: Contact[]; products: Product[] }) {
    const [lines, setLines] = useState<Line[]>([emptyLine()]);
    const [discount, setDiscount] = useState('');
    const [paymentMethod, setPaymentMethod] = useState<PaymentMethod>('cash');

    const subtotal = lines.reduce((sum, line) => sum + lineTotal(line), 0);
    const total = Math.max(subtotal - Number(discount || 0), 0);
    const onCredit = !paidOnSale.includes(paymentMethod);

    function update(key: number, changes: Partial<Line>) {
        setLines((current) => current.map((line) => (line.key === key ? { ...line, ...changes } : line)));
    }

    function chooseProduct(key: number, productId: string) {
        const product = products.find((item) => String(item.id) === productId);

        update(key, { productId, unitPrice: product ? Number(product.price).toFixed(2) : '' });
    }

    return (
        <AppLayout title="Nova venda">
            <PageHeader title="Nova venda" />

            <Form action="/vendas" method="post" className="grid gap-6 lg:grid-cols-3">
                {({ errors, processing }) => (
                    <>
                        <section className={`${card} p-6 lg:col-span-2`}>
                            <h2 className="mb-4 font-semibold">Itens</h2>
                            {errors.items && <p className="mb-3 text-sm text-red-600">{errors.items}</p>}

                            <div className="space-y-3">
                                {lines.map((line, index) => {
                                    const product = products.find((item) => String(item.id) === line.productId);
                                    const error = (field: string) =>
                                        errors[`items.${index}.${field}` as keyof typeof errors];

                                    return (
                                        <div
                                            key={line.key}
                                            className="grid grid-cols-12 items-start gap-2 rounded-md border border-zinc-100 p-3"
                                        >
                                            <div className="col-span-12 sm:col-span-5">
                                                <select
                                                    name={`items[${index}][product_id]`}
                                                    value={line.productId}
                                                    onChange={(event) => chooseProduct(line.key, event.target.value)}
                                                    aria-invalid={error('product_id') ? true : undefined}
                                                    className={control}
                                                    required
                                                >
                                                    <option value="">Produto…</option>
                                                    {products.map((item) => (
                                                        <option key={item.id} value={item.id}>
                                                            {item.name}
                                                        </option>
                                                    ))}
                                                </select>
                                                <p className="mt-1 text-xs text-zinc-500">
                                                    {product
                                                        ? `Em estoque: ${quantity(product.stock, product.unit)}`
                                                        : ' '}
                                                </p>
                                                {error('product_id') && (
                                                    <p className="text-xs text-red-600">{error('product_id')}</p>
                                                )}
                                            </div>
                                            <div className="col-span-4 sm:col-span-2">
                                                <input
                                                    name={`items[${index}][quantity]`}
                                                    type="number"
                                                    step="0.001"
                                                    min="0"
                                                    value={line.quantity}
                                                    onChange={(event) =>
                                                        update(line.key, { quantity: event.target.value })
                                                    }
                                                    aria-label="Quantidade"
                                                    aria-invalid={error('quantity') ? true : undefined}
                                                    className={control}
                                                />
                                                {error('quantity') && (
                                                    <p className="mt-1 text-xs text-red-600">{error('quantity')}</p>
                                                )}
                                            </div>
                                            <div className="col-span-4 sm:col-span-2">
                                                <input
                                                    name={`items[${index}][unit_price]`}
                                                    type="number"
                                                    step="0.01"
                                                    min="0"
                                                    value={line.unitPrice}
                                                    onChange={(event) =>
                                                        update(line.key, { unitPrice: event.target.value })
                                                    }
                                                    aria-label="Preço unitário"
                                                    aria-invalid={error('unit_price') ? true : undefined}
                                                    className={control}
                                                />
                                                {error('unit_price') && (
                                                    <p className="mt-1 text-xs text-red-600">{error('unit_price')}</p>
                                                )}
                                            </div>
                                            <div className="col-span-3 py-2 text-right text-sm font-medium tabular-nums sm:col-span-2">
                                                {money(lineTotal(line))}
                                            </div>
                                            <div className="col-span-1 py-1.5 text-right">
                                                {lines.length > 1 && (
                                                    <button
                                                        type="button"
                                                        onClick={() =>
                                                            setLines((current) =>
                                                                current.filter((item) => item.key !== line.key),
                                                            )
                                                        }
                                                        className="text-lg leading-none text-zinc-400 hover:text-red-600"
                                                        aria-label="Remover item"
                                                    >
                                                        ×
                                                    </button>
                                                )}
                                            </div>
                                        </div>
                                    );
                                })}
                            </div>

                            <button
                                type="button"
                                onClick={() => setLines((current) => [...current, emptyLine()])}
                                className={`${button.secondary} mt-4`}
                            >
                                Adicionar item
                            </button>
                        </section>

                        <section className={`${card} space-y-4 p-6`}>
                            <h2 className="font-semibold">Pagamento</h2>
                            <Select label="Cliente" name="customer_id" error={errors.customer_id}>
                                <option value="">Consumidor final</option>
                                {customers.map((customer) => (
                                    <option key={customer.id} value={customer.id}>
                                        {customer.name}
                                    </option>
                                ))}
                            </Select>
                            <Select
                                label="Forma de pagamento"
                                name="payment_method"
                                value={paymentMethod}
                                onChange={(event) => setPaymentMethod(event.target.value as PaymentMethod)}
                                error={errors.payment_method}
                            >
                                {Object.entries(paymentMethods).map(([value, label]) => (
                                    <option key={value} value={value}>
                                        {label}
                                    </option>
                                ))}
                            </Select>
                            {onCredit && (
                                <Input
                                    label="Vencimento"
                                    name="due_on"
                                    type="date"
                                    error={errors.due_on}
                                    hint="Em branco, vence hoje. A venda fica em aberto no financeiro."
                                />
                            )}
                            <Input
                                label="Desconto (R$)"
                                name="discount"
                                type="number"
                                step="0.01"
                                min="0"
                                value={discount}
                                onChange={(event) => setDiscount(event.target.value)}
                                error={errors.discount}
                            />
                            <Textarea label="Observações" name="notes" error={errors.notes} />

                            <dl className="space-y-1 border-t border-zinc-200 pt-4 text-sm">
                                <div className="flex justify-between">
                                    <dt className="text-zinc-500">Subtotal</dt>
                                    <dd className="tabular-nums">{money(subtotal)}</dd>
                                </div>
                                <div className="flex justify-between">
                                    <dt className="text-zinc-500">Desconto</dt>
                                    <dd className="tabular-nums">− {money(discount || 0)}</dd>
                                </div>
                                <div className="flex justify-between text-lg font-semibold">
                                    <dt>Total</dt>
                                    <dd className="tabular-nums">{money(total)}</dd>
                                </div>
                            </dl>

                            <div className="flex gap-2">
                                <button type="submit" disabled={processing} className={`${button.primary} flex-1`}>
                                    Finalizar venda
                                </button>
                                <Link href="/vendas" className={button.secondary}>
                                    Cancelar
                                </Link>
                            </div>
                        </section>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
