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

            {can_update && <CloseCompany company={company} />}
        </AppLayout>
    );
}

function CloseCompany({ company }: { company: Company }) {
    return (
        <section className={`${card} mt-8 border-red-200 p-6`}>
            <h2 className="text-base font-semibold text-red-700">Excluir a empresa</h2>
            <p className="mt-1 max-w-2xl text-sm text-zinc-600">
                Apaga de vez a empresa e tudo o que foi registrado nela: clientes, fornecedores, produtos, movimentações
                de estoque, vendas, lançamentos financeiros e as contas de toda a equipe. Não há como desfazer.
            </p>

            <Form
                action="/empresa"
                method="delete"
                resetOnError={['current_password']}
                onBefore={() => confirm(`Excluir ${company.name} e todos os dados? Esta ação não pode ser desfeita.`)}
                className="mt-4 grid max-w-xl gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Input
                            label={`Digite o nome da empresa, ${company.name}, para confirmar`}
                            name="company_name"
                            autoComplete="off"
                            required
                            error={errors.company_name}
                        />
                        <Input
                            label="Sua senha"
                            name="current_password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.current_password}
                        />
                        <div>
                            <button type="submit" disabled={processing} className={button.danger}>
                                Excluir a empresa
                            </button>
                        </div>
                    </>
                )}
            </Form>
        </section>
    );
}
