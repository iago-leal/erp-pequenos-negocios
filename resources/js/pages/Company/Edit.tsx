import { Form } from '@inertiajs/react';

import { Input } from '../../components/Field';
import PageHeader from '../../components/PageHeader';
import AppLayout from '../../layouts/AppLayout';
import { button, card } from '../../lib/ui';
import type { Company } from '../../types';

export default function CompanyEdit({ company, can_update }: { company: Company; can_update: boolean }) {
    return (
        <AppLayout title="Empresa">
            <PageHeader
                title="Empresa"
                description={
                    can_update
                        ? 'Dados que identificam a sua empresa.'
                        : 'Só o responsável pela empresa pode alterar estes dados.'
                }
            />

            <Form action="/empresa" method="put" className={`${card} grid gap-4 p-6 sm:grid-cols-2`}>
                {({ errors, processing }) => (
                    <>
                        <Input
                            label="Nome"
                            name="name"
                            defaultValue={company.name}
                            required
                            disabled={!can_update}
                            error={errors.name}
                        />
                        <Input
                            label="CNPJ ou CPF"
                            name="document"
                            defaultValue={company.document ?? ''}
                            disabled={!can_update}
                            error={errors.document}
                        />
                        {can_update && (
                            <div className="sm:col-span-2">
                                <button type="submit" disabled={processing} className={button.primary}>
                                    Salvar
                                </button>
                            </div>
                        )}
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
