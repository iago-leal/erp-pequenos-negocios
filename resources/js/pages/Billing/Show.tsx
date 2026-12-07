import { Form, Link, usePage } from '@inertiajs/react';
import { useState } from 'react';

import Badge from '../../components/Badge';
import { Input } from '../../components/Field';
import PageHeader from '../../components/PageHeader';
import AppLayout from '../../layouts/AppLayout';
import {
    cents,
    chargeMethods,
    chargeStatuses,
    date,
    dateTime,
    money,
    plans,
    subscriptionStatuses,
} from '../../lib/format';
import { button, card, table } from '../../lib/ui';
import type { ChargeMethod, ChargeStatus, Plan, SubscriptionCharge } from '../../types';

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
    annual_price,
    trial_days,
    grace_days,
    can_manage,
    online_payment,
    auto_renew_plan,
    card_last_digits,
    charges,
}: {
    price: string;
    annual_price: string;
    trial_days: number;
    grace_days: number;
    can_manage: boolean;
    online_payment: boolean;
    auto_renew_plan: Plan | null;
    card_last_digits: string | null;
    charges: SubscriptionCharge[];
}) {
    const { subscription } = usePage().props.auth;
    const yearOfMonths = Number(price) * 12;
    const savings = yearOfMonths - Number(annual_price);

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
                <ul className="mt-2 list-disc space-y-1 pl-5 text-sm text-zinc-600">
                    <li>Todos os módulos: vendas, produtos, estoque, financeiro, clientes e fornecedores.</li>
                    <li>Equipe sem limite de pessoas.</li>
                    <li>{trial_days} dias de teste gratuito ao cadastrar a empresa.</li>
                    <li>
                        Depois do vencimento, {grace_days} dias de tolerância. Passado esse prazo, o sistema fica
                        somente para consulta até o pagamento, sem perder nenhum dado.
                    </li>
                </ul>

                <div className="mt-6 grid gap-4 sm:grid-cols-2">
                    <div className="rounded-lg border border-zinc-200 p-5">
                        <p className="text-sm font-medium text-zinc-500">Mensal</p>
                        <p className="mt-1 text-2xl font-semibold text-emerald-800">
                            {money(price)}
                            <span className="text-sm font-normal text-zinc-500"> por mês</span>
                        </p>
                        <p className="mt-2 text-sm text-zinc-600">Paga mês a mês, sem fidelidade.</p>
                    </div>
                    <div className="rounded-lg border-2 border-emerald-600 p-5">
                        <p className="flex items-center justify-between text-sm font-medium text-zinc-500">
                            Anual
                            {savings > 0 && (
                                <span className="rounded-full bg-emerald-100 px-2.5 py-0.5 text-xs font-medium text-emerald-800">
                                    Economize {money(savings)}
                                </span>
                            )}
                        </p>
                        <p className="mt-1 text-2xl font-semibold text-emerald-800">
                            {money(annual_price)}
                            <span className="text-sm font-normal text-zinc-500"> por ano</span>
                        </p>
                        <p className="mt-2 text-sm text-zinc-600">
                            Equivale a {money(Number(annual_price) / 12)} por mês, num único pagamento.
                        </p>
                    </div>
                </div>

                {!(can_manage && online_payment) && (
                    <p className="mt-6 rounded-md bg-zinc-50 px-4 py-3 text-sm text-zinc-600">
                        {can_manage
                            ? 'O pagamento on-line estará disponível em breve. Até lá, fale com o suporte para pagar e liberar o acesso.'
                            : 'Só o responsável pela empresa pode tratar do pagamento.'}
                    </p>
                )}
            </section>

            {can_manage && auto_renew_plan && <AutoRenewal plan={auto_renew_plan} lastDigits={card_last_digits} />}

            {can_manage && online_payment && <PaymentForm price={price} annualPrice={annual_price} />}

            {can_manage && charges.length > 0 && <ChargeHistory charges={charges} />}
        </AppLayout>
    );
}

const statusBadge: Record<ChargeStatus, 'amber' | 'green' | 'zinc'> = {
    pending: 'amber',
    paid: 'green',
    failed: 'zinc',
};

function Choice<T extends string>({
    name,
    value,
    current,
    onChange,
    title,
    detail,
}: {
    name: string;
    value: T;
    current: T;
    onChange: (value: T) => void;
    title: string;
    detail?: string;
}) {
    const selected = value === current;

    return (
        <label
            className={`flex cursor-pointer flex-col rounded-lg border p-4 text-sm ${
                selected ? 'border-emerald-600 ring-2 ring-emerald-600/20' : 'border-zinc-200'
            }`}
        >
            <span className="flex items-center gap-2 font-medium text-zinc-900">
                <input
                    type="radio"
                    name={name}
                    value={value}
                    checked={selected}
                    onChange={() => onChange(value)}
                    className="accent-emerald-700"
                />
                {title}
            </span>
            {detail && <span className="mt-1 pl-6 text-zinc-500">{detail}</span>}
        </label>
    );
}

function PaymentForm({ price, annualPrice }: { price: string; annualPrice: string }) {
    const [plan, setPlan] = useState<Plan>('monthly');
    const [method, setMethod] = useState<ChargeMethod>('pix');

    return (
        <section className={`${card} mt-6 p-6`}>
            <h2 className="text-base font-semibold">Pagar agora</h2>
            <p className="mt-1 text-sm text-zinc-600">
                O pagamento é processado pela Appmax. O acesso é liberado assim que o pagamento é confirmado.
            </p>

            <Form action="/assinatura/cobrancas" method="post" className="mt-6 space-y-6">
                {({ errors, processing }) => (
                    <>
                        <fieldset className="grid gap-3 sm:grid-cols-2">
                            <legend className="mb-2 text-sm font-medium text-zinc-700">Plano</legend>
                            <Choice
                                name="plan"
                                value="monthly"
                                current={plan}
                                onChange={setPlan}
                                title={`Mensal: ${money(price)}`}
                            />
                            <Choice
                                name="plan"
                                value="annual"
                                current={plan}
                                onChange={setPlan}
                                title={`Anual: ${money(annualPrice)}`}
                            />
                        </fieldset>

                        <fieldset className="grid gap-3 sm:grid-cols-3">
                            <legend className="mb-2 text-sm font-medium text-zinc-700">Forma de pagamento</legend>
                            <Choice
                                name="method"
                                value="pix"
                                current={method}
                                onChange={setMethod}
                                title="Pix"
                                detail="Confirmação em instantes."
                            />
                            <Choice
                                name="method"
                                value="boleto"
                                current={method}
                                onChange={setMethod}
                                title="Boleto"
                                detail="Confirmação em até 3 dias úteis."
                            />
                            <Choice
                                name="method"
                                value="card"
                                current={method}
                                onChange={setMethod}
                                title="Cartão de crédito"
                                detail="Pode renovar sozinho."
                            />
                            {errors.method && <p className="text-sm text-red-600 sm:col-span-3">{errors.method}</p>}
                        </fieldset>

                        <div className="grid gap-4 sm:grid-cols-2">
                            <Input
                                label="CPF ou CNPJ de quem paga"
                                name="document"
                                inputMode="numeric"
                                required
                                error={errors.document}
                            />
                            <Input label="Telefone com DDD" name="phone" type="tel" required error={errors.phone} />
                        </div>

                        {method === 'card' && (
                            <div className="grid gap-4 sm:grid-cols-4">
                                <Input
                                    label="Número do cartão"
                                    name="card_number"
                                    inputMode="numeric"
                                    autoComplete="cc-number"
                                    required
                                    className="sm:col-span-2"
                                    error={errors.card_number}
                                />
                                <Input
                                    label="Nome impresso no cartão"
                                    name="card_holder"
                                    autoComplete="cc-name"
                                    required
                                    className="sm:col-span-2"
                                    error={errors.card_holder}
                                />
                                <Input
                                    label="Mês de validade"
                                    name="card_month"
                                    inputMode="numeric"
                                    autoComplete="cc-exp-month"
                                    placeholder="MM"
                                    required
                                    error={errors.card_month}
                                />
                                <Input
                                    label="Ano de validade"
                                    name="card_year"
                                    inputMode="numeric"
                                    autoComplete="cc-exp-year"
                                    placeholder="AAAA"
                                    required
                                    error={errors.card_year}
                                />
                                <Input
                                    label="Código de segurança"
                                    name="card_cvv"
                                    inputMode="numeric"
                                    autoComplete="cc-csc"
                                    required
                                    error={errors.card_cvv}
                                />
                                <label className="flex items-start gap-2 text-sm text-zinc-700 sm:col-span-4">
                                    <input
                                        type="checkbox"
                                        name="auto_renew"
                                        value="1"
                                        defaultChecked
                                        className="mt-0.5 accent-emerald-700"
                                    />
                                    <span>
                                        Renovar automaticamente neste cartão a cada {plan === 'annual' ? 'ano' : 'mês'}.
                                        Você pode desligar quando quiser. O ERP não guarda o número do cartão: guarda só
                                        o código que a Appmax devolve e os 4 últimos dígitos.
                                    </span>
                                </label>
                            </div>
                        )}

                        <button type="submit" disabled={processing} className={button.primary}>
                            {processing ? 'Processando...' : `Pagar ${money(plan === 'annual' ? annualPrice : price)}`}
                        </button>
                    </>
                )}
            </Form>
        </section>
    );
}

function AutoRenewal({ plan, lastDigits }: { plan: Plan; lastDigits: string | null }) {
    return (
        <section className={`${card} mt-6 flex flex-wrap items-center justify-between gap-4 p-6`}>
            <div>
                <h2 className="text-base font-semibold">Renovação automática ligada</h2>
                <p className="mt-1 text-sm text-zinc-600">
                    Plano {plans[plan].toLowerCase()}, no cartão final {lastDigits ?? '----'}. A cobrança é feita um dia
                    antes do vencimento.
                </p>
            </div>
            <Form action="/assinatura/renovacao-automatica" method="delete">
                {({ processing }) => (
                    <button type="submit" disabled={processing} className={button.secondary}>
                        Desligar e apagar o cartão
                    </button>
                )}
            </Form>
        </section>
    );
}

function ChargeHistory({ charges }: { charges: SubscriptionCharge[] }) {
    return (
        <section className="mt-6">
            <h2 className="mb-3 text-base font-semibold">Pagamentos recentes</h2>
            <div className={table.wrapper}>
                <table className={table.table}>
                    <thead className={table.head}>
                        <tr>
                            <th className={table.th}>Data</th>
                            <th className={table.th}>Plano</th>
                            <th className={table.th}>Forma</th>
                            <th className={table.th}>Valor</th>
                            <th className={table.th}>Situação</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-zinc-100">
                        {charges.map((charge) => (
                            <tr key={charge.id} className={table.row}>
                                <td className={table.td}>
                                    <Link href={`/assinatura/cobrancas/${charge.id}`} className={button.link}>
                                        {dateTime(charge.created_at)}
                                    </Link>
                                </td>
                                <td className={table.td}>{plans[charge.plan]}</td>
                                <td className={table.td}>{chargeMethods[charge.method]}</td>
                                <td className={table.td}>{cents(charge.amount_cents)}</td>
                                <td className={table.td}>
                                    <Badge tone={statusBadge[charge.status]}>{chargeStatuses[charge.status]}</Badge>
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </section>
    );
}
