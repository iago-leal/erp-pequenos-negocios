import { usePage } from '@inertiajs/react';

import PageHeader from '../../components/PageHeader';
import AppLayout from '../../layouts/AppLayout';
import { date, money, subscriptionStatuses } from '../../lib/format';
import { card } from '../../lib/ui';

const accessLabel = {
    trial: 'Teste gratuito até',
    active: 'Acesso pago até',
    past_due: 'Venceu em',
    blocked: 'Venceu em',
};

const statusTone = {
    trial: 'bg-sky-100 text-sky-800',
    active: 'bg-emerald-100 text-emerald-800',
    past_due: 'bg-amber-100 text-amber-800',
    blocked: 'bg-red-100 text-red-800',
};

export default function BillingShow({
    price,
    trial_days,
    grace_days,
    can_manage,
}: {
    price: string;
    trial_days: number;
    grace_days: number;
    can_manage: boolean;
}) {
    const { subscription } = usePage().props.auth;

    return (
        <AppLayout title="Assinatura">
            <PageHeader title="Assinatura" description="O plano da sua empresa e até quando o acesso está garantido." />

            {subscription && (
                <section className={`${card} grid gap-6 p-6 sm:grid-cols-3`}>
                    <div>
                        <p className="text-sm text-zinc-500">Situação</p>
                        <span
                            className={`mt-1 inline-block rounded-full px-2.5 py-0.5 text-sm font-medium ${statusTone[subscription.status]}`}
                        >
                            {subscriptionStatuses[subscription.status]}
                        </span>
                    </div>
                    <div>
                        <p className="text-sm text-zinc-500">{accessLabel[subscription.status]}</p>
                        <p className="mt-1 text-lg font-semibold">{date(subscription.access_until)}</p>
                    </div>
                    <div>
                        <p className="text-sm text-zinc-500">Somente consulta a partir de</p>
                        <p className="mt-1 text-lg font-semibold">{date(subscription.blocks_on)}</p>
                    </div>
                </section>
            )}

            <section className={`${card} mt-6 p-6`}>
                <h2 className="text-base font-semibold">Plano único</h2>
                <p className="mt-1 text-2xl font-semibold text-emerald-800">
                    {money(price)}
                    <span className="text-sm font-normal text-zinc-500"> por mês</span>
                </p>
                <ul className="mt-4 list-disc space-y-1 pl-5 text-sm text-zinc-600">
                    <li>Todos os módulos: vendas, produtos, estoque, financeiro, clientes e fornecedores.</li>
                    <li>Equipe sem limite de pessoas.</li>
                    <li>{trial_days} dias de teste gratuito ao cadastrar a empresa.</li>
                    <li>
                        Depois do vencimento, {grace_days} dias de tolerância. Passado esse prazo, o sistema fica
                        somente para consulta até o pagamento, sem perder nenhum dado.
                    </li>
                </ul>
                <p className="mt-4 rounded-md bg-zinc-50 px-4 py-3 text-sm text-zinc-600">
                    {can_manage
                        ? 'O pagamento on-line estará disponível em breve. Até lá, fale com o suporte para pagar e liberar o acesso.'
                        : 'Só o responsável pela empresa pode tratar do pagamento.'}
                </p>
            </section>
        </AppLayout>
    );
}
