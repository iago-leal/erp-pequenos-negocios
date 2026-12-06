import { Form as InertiaForm, Link } from '@inertiajs/react';
import { useState } from 'react';

import { Input, Select, Textarea } from '../../components/Field';
import PageHeader from '../../components/PageHeader';
import AppLayout from '../../layouts/AppLayout';
import { entryKinds } from '../../lib/format';
import { button, card } from '../../lib/ui';
import type { Contact, EntryKind, FinancialEntry } from '../../types';

interface Props {
    entry?: FinancialEntry;
    customers: Contact[];
    suppliers: Contact[];
}

export default function Form({ entry, customers, suppliers }: Props) {
    const [kind, setKind] = useState<EntryKind>(entry?.kind ?? 'payable');
    const title = entry ? 'Editar lançamento' : 'Novo lançamento';

    return (
        <AppLayout title={title}>
            <PageHeader title={title} />

            <InertiaForm
                action={entry ? `/financeiro/${entry.id}` : '/financeiro'}
                method={entry ? 'put' : 'post'}
                className={`${card} grid gap-4 p-6 sm:grid-cols-2`}
            >
                {({ errors, processing }) => (
                    <>
                        <Select
                            label="Tipo"
                            name="kind"
                            value={kind}
                            onChange={(event) => setKind(event.target.value as EntryKind)}
                            error={errors.kind}
                        >
                            <option value="payable">{entryKinds.payable}</option>
                            <option value="receivable">{entryKinds.receivable}</option>
                        </Select>
                        <Input
                            label="Descrição"
                            name="description"
                            defaultValue={entry?.description}
                            required
                            error={errors.description}
                        />
                        <Input
                            label="Valor (R$)"
                            name="amount"
                            type="number"
                            step="0.01"
                            min="0.01"
                            defaultValue={entry?.amount}
                            required
                            error={errors.amount}
                        />
                        <Input
                            label="Vencimento"
                            name="due_on"
                            type="date"
                            defaultValue={entry?.due_on}
                            required
                            error={errors.due_on}
                        />
                        {kind === 'receivable' ? (
                            <Select
                                label="Cliente"
                                name="customer_id"
                                defaultValue={entry?.customer_id ?? ''}
                                error={errors.customer_id}
                            >
                                <option value="">Nenhum</option>
                                {customers.map((customer) => (
                                    <option key={customer.id} value={customer.id}>
                                        {customer.name}
                                    </option>
                                ))}
                            </Select>
                        ) : (
                            <Select
                                label="Fornecedor"
                                name="supplier_id"
                                defaultValue={entry?.supplier_id ?? ''}
                                error={errors.supplier_id}
                            >
                                <option value="">Nenhum</option>
                                {suppliers.map((supplier) => (
                                    <option key={supplier.id} value={supplier.id}>
                                        {supplier.name}
                                    </option>
                                ))}
                            </Select>
                        )}
                        <Textarea
                            label="Observações"
                            name="notes"
                            defaultValue={entry?.notes ?? ''}
                            error={errors.notes}
                            className="sm:col-span-2"
                        />
                        <div className="flex gap-2 sm:col-span-2">
                            <button type="submit" disabled={processing} className={button.primary}>
                                Salvar
                            </button>
                            <Link href="/financeiro" className={button.secondary}>
                                Cancelar
                            </Link>
                        </div>
                    </>
                )}
            </InertiaForm>
        </AppLayout>
    );
}
