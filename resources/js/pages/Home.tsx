import { Head, Link, usePage } from '@inertiajs/react';

import { money } from '../lib/format';
import { button } from '../lib/ui';

const modules = [
    {
        title: 'Vendas',
        text: 'Registre vendas com vários itens, desconto e forma de pagamento. O estoque baixa sozinho e o recebimento entra no financeiro.',
    },
    {
        title: 'Produtos e estoque',
        text: 'Cadastre produtos com código, custo, preço e estoque mínimo, e acompanhe entradas, saídas e ajustes de inventário.',
    },
    {
        title: 'Contas a pagar e a receber',
        text: 'Veja o que vence hoje, o que está atrasado e o que já foi pago, com filtros por situação e período.',
    },
    {
        title: 'Clientes e fornecedores',
        text: 'Guarde CPF ou CNPJ, contatos e observações de quem compra de você e de quem vende para você.',
    },
    {
        title: 'Painel do dia',
        text: 'Abra o sistema e veja as vendas do dia e do mês, as contas vencidas e os produtos que estão acabando.',
    },
    {
        title: 'Equipe',
        text: 'Convide quantas pessoas quiser. Cada uma entra com a própria senha, e só o responsável mexe na conta da empresa.',
    },
];

const steps = [
    { title: 'Cadastre a empresa', text: 'Leva um minuto e não pede cartão de crédito.' },
    { title: 'Inclua produtos e clientes', text: 'Cadastre o que você vende e para quem vende.' },
    { title: 'Registre as vendas', text: 'O estoque e o caixa se atualizam a cada venda.' },
];

export default function Home({
    price,
    annual_price,
    trial_days,
    grace_days,
}: {
    price: string;
    annual_price: string;
    trial_days: number;
    grace_days: number;
}) {
    const { name, auth } = usePage().props;
    const savings = Number(price) * 12 - Number(annual_price);
    const trial = `${trial_days} dias grátis`;

    const faq = [
        {
            question: 'Preciso de cartão de crédito para testar?',
            answer: `Não. O teste de ${trial_days} dias começa assim que você cadastra a empresa, sem nenhum dado de pagamento.`,
        },
        {
            question: 'O que acontece quando o teste acaba?',
            answer: `Você escolhe o plano mensal ou o anual. Se ainda não tiver pago, tem mais ${grace_days} dias de tolerância. Depois disso, o sistema fica somente para consulta até o pagamento, e nenhum dado é apagado.`,
        },
        {
            question: 'Tenho fidelidade?',
            answer: 'Não. O plano mensal pode ser interrompido quando você quiser, e o anual vale pelos 12 meses pagos.',
        },
        {
            question: 'Outras empresas veem os meus dados?',
            answer: 'Não. Cada empresa tem a própria conta e enxerga só os próprios clientes, produtos, vendas e lançamentos.',
        },
        {
            question: 'O sistema emite nota fiscal?',
            answer: 'Ainda não. Hoje ele cuida de vendas, estoque, financeiro e cadastros. A emissão de nota fiscal continua com o seu contador ou emissor atual.',
        },
    ];

    return (
        <div className="min-h-screen bg-white text-zinc-900">
            <Head title={`${name} · Gestão simples para pequenos negócios`}>
                <meta
                    name="description"
                    content="Vendas, estoque, contas a pagar e a receber, clientes e fornecedores num só lugar, para pequenos negócios. Teste grátis, sem cartão de crédito."
                />
            </Head>

            <header className="border-b border-zinc-100">
                <div className="mx-auto flex max-w-6xl items-center justify-between gap-4 px-4 py-4 sm:px-8">
                    <span className="text-lg font-semibold text-emerald-900">{name}</span>
                    <nav className="flex items-center gap-3">
                        {auth.user ? (
                            <Link href="/painel" className={button.primary}>
                                Ir para o painel
                            </Link>
                        ) : (
                            <>
                                <Link href="/login" className={button.link}>
                                    Entrar
                                </Link>
                                <Link href="/cadastro" className={`${button.primary} whitespace-nowrap`}>
                                    Testar grátis
                                </Link>
                            </>
                        )}
                    </nav>
                </div>
            </header>

            <main>
                <section className="bg-gradient-to-b from-emerald-50 to-white">
                    <div className="mx-auto max-w-6xl px-4 py-20 sm:px-8 sm:py-28">
                        <p className="text-sm font-semibold tracking-wide text-emerald-700 uppercase">
                            Para lojas, mercearias, oficinas e pequenos comércios
                        </p>
                        <h1 className="mt-3 max-w-3xl text-4xl font-semibold tracking-tight text-zinc-900 sm:text-5xl">
                            As vendas, o estoque e as contas da sua empresa num só lugar.
                        </h1>
                        <p className="mt-6 max-w-2xl text-lg text-zinc-600">
                            Troque a planilha e o caderno por um sistema simples, que a sua equipe aprende no primeiro
                            dia e que mostra, todo dia, quanto você vendeu, o que tem para pagar e o que está acabando.
                        </p>
                        <div className="mt-8 flex flex-wrap items-center gap-4">
                            <Link href="/cadastro" className={`${button.primary} px-6 py-3 text-base`}>
                                Começar com {trial}
                            </Link>
                            <span className="text-sm text-zinc-500">Sem cartão de crédito e sem instalação.</span>
                        </div>
                    </div>
                </section>

                <section id="recursos" className="mx-auto max-w-6xl px-4 py-20 sm:px-8">
                    <h2 className="text-3xl font-semibold tracking-tight">Tudo o que o dia a dia pede</h2>
                    <p className="mt-3 max-w-2xl text-zinc-600">
                        Os módulos conversam entre si: uma venda baixa o estoque e lança o recebimento, sem digitar nada
                        duas vezes.
                    </p>
                    <div className="mt-10 grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
                        {modules.map((module) => (
                            <div key={module.title} className="rounded-lg border border-zinc-200 p-6">
                                <h3 className="font-semibold text-emerald-900">{module.title}</h3>
                                <p className="mt-2 text-sm text-zinc-600">{module.text}</p>
                            </div>
                        ))}
                    </div>
                </section>

                <section className="bg-zinc-50">
                    <div className="mx-auto max-w-6xl px-4 py-20 sm:px-8">
                        <h2 className="text-3xl font-semibold tracking-tight">Comece hoje, em três passos</h2>
                        <ol className="mt-10 grid gap-6 sm:grid-cols-3">
                            {steps.map((step, index) => (
                                <li key={step.title} className="rounded-lg bg-white p-6 shadow-sm ring-1 ring-zinc-200">
                                    <span className="flex h-8 w-8 items-center justify-center rounded-full bg-emerald-700 text-sm font-semibold text-white">
                                        {index + 1}
                                    </span>
                                    <h3 className="mt-4 font-semibold">{step.title}</h3>
                                    <p className="mt-1 text-sm text-zinc-600">{step.text}</p>
                                </li>
                            ))}
                        </ol>
                    </div>
                </section>

                <section id="precos" className="mx-auto max-w-6xl px-4 py-20 sm:px-8">
                    <h2 className="text-3xl font-semibold tracking-tight">Um plano, com tudo incluído</h2>
                    <p className="mt-3 max-w-2xl text-zinc-600">
                        Todos os módulos e equipe sem limite de pessoas. Comece com {trial} e escolha depois como
                        prefere pagar.
                    </p>
                    <div className="mt-10 grid max-w-4xl gap-6 sm:grid-cols-2">
                        <div className="rounded-lg border border-zinc-200 p-8">
                            <h3 className="font-semibold">Mensal</h3>
                            <p className="mt-4 text-4xl font-semibold text-emerald-800">
                                {money(price)}
                                <span className="text-base font-normal text-zinc-500"> por mês</span>
                            </p>
                            <p className="mt-3 text-sm text-zinc-600">Paga mês a mês, sem fidelidade.</p>
                            <Link href="/cadastro" className={`${button.secondary} mt-8 w-full`}>
                                Começar com {trial}
                            </Link>
                        </div>
                        <div className="rounded-lg border-2 border-emerald-600 p-8">
                            <div className="flex items-center justify-between gap-2">
                                <h3 className="font-semibold">Anual</h3>
                                {savings > 0 && (
                                    <span className="rounded-full bg-emerald-100 px-2.5 py-0.5 text-xs font-medium text-emerald-800">
                                        Economize {money(savings)}
                                    </span>
                                )}
                            </div>
                            <p className="mt-4 text-4xl font-semibold text-emerald-800">
                                {money(annual_price)}
                                <span className="text-base font-normal text-zinc-500"> por ano</span>
                            </p>
                            <p className="mt-3 text-sm text-zinc-600">
                                Equivale a {money(Number(annual_price) / 12)} por mês, num único pagamento.
                            </p>
                            <Link href="/cadastro" className={`${button.primary} mt-8 w-full`}>
                                Começar com {trial}
                            </Link>
                        </div>
                    </div>
                </section>

                <section id="duvidas" className="bg-zinc-50">
                    <div className="mx-auto max-w-3xl px-4 py-20 sm:px-8">
                        <h2 className="text-3xl font-semibold tracking-tight">Dúvidas frequentes</h2>
                        <dl className="mt-10 space-y-6">
                            {faq.map((item) => (
                                <div key={item.question} className="rounded-lg bg-white p-6 ring-1 ring-zinc-200">
                                    <dt className="font-semibold">{item.question}</dt>
                                    <dd className="mt-2 text-sm text-zinc-600">{item.answer}</dd>
                                </div>
                            ))}
                        </dl>
                    </div>
                </section>

                <section className="bg-emerald-900">
                    <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-6 px-4 py-16 sm:px-8">
                        <div>
                            <h2 className="text-2xl font-semibold text-white">Organize a sua empresa ainda hoje.</h2>
                            <p className="mt-2 text-emerald-100">
                                {trial}, sem cartão de crédito. Depois, a partir de {money(price)} por mês.
                            </p>
                        </div>
                        <Link
                            href="/cadastro"
                            className="inline-flex items-center justify-center rounded-md bg-white px-6 py-3 text-base font-medium text-emerald-900 shadow-sm transition hover:bg-emerald-50"
                        >
                            Criar a conta da empresa
                        </Link>
                    </div>
                </section>
            </main>

            <footer className="border-t border-zinc-100">
                <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-4 px-4 py-8 text-sm text-zinc-500 sm:px-8">
                    <span>
                        © {new Date().getFullYear()} {name}
                    </span>
                    <div className="flex gap-4">
                        <Link href="/login" className="hover:text-zinc-700">
                            Entrar
                        </Link>
                        <Link href="/cadastro" className="hover:text-zinc-700">
                            Criar conta
                        </Link>
                    </div>
                </div>
            </footer>
        </div>
    );
}
