import { Head, Link, router, usePage } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import { date } from '../lib/format';
import type { Subscription } from '../types';

const navigation = [
    { href: '/', label: 'Painel' },
    { href: '/vendas', label: 'Vendas' },
    { href: '/produtos', label: 'Produtos' },
    { href: '/estoque', label: 'Estoque' },
    { href: '/financeiro', label: 'Financeiro' },
    { href: '/clientes', label: 'Clientes' },
    { href: '/fornecedores', label: 'Fornecedores' },
];

const settings = [
    { href: '/equipe', label: 'Equipe' },
    { href: '/empresa', label: 'Empresa' },
    { href: '/assinatura', label: 'Assinatura' },
];

function isCurrent(url: string, href: string): boolean {
    const path = url.split('?')[0];

    return href === '/' ? path === '/' : path === href || path.startsWith(`${href}/`);
}

export default function AppLayout({ title, children }: { title: string; children: ReactNode }) {
    const page = usePage();
    const { success, error } = page.flash;
    const { user, company, subscription } = page.props.auth;
    const [open, setOpen] = useState(false);

    const renderLink = (item: { href: string; label: string }) => (
        <Link
            key={item.href}
            href={item.href}
            onClick={() => setOpen(false)}
            className={`block rounded-md px-3 py-2 text-sm font-medium ${
                isCurrent(page.url, item.href) ? 'bg-emerald-800 text-white' : 'text-emerald-50 hover:bg-emerald-800/60'
            }`}
        >
            {item.label}
        </Link>
    );

    return (
        <div className="min-h-screen bg-zinc-50 text-zinc-900 lg:flex">
            <Head title={`${title} · ${page.props.name}`} />

            <aside className="bg-emerald-900 lg:fixed lg:inset-y-0 lg:flex lg:w-60 lg:flex-col">
                <div className="flex items-center justify-between px-5 py-4">
                    <Link href="/" className="min-w-0">
                        <span className="block truncate text-lg font-semibold text-white">
                            {company?.name ?? page.props.name}
                        </span>
                        {company && <span className="block text-xs text-emerald-200">{page.props.name}</span>}
                    </Link>
                    <button
                        type="button"
                        onClick={() => setOpen(!open)}
                        className="rounded-md px-2 py-1 text-sm text-emerald-50 ring-1 ring-emerald-700 lg:hidden"
                    >
                        Menu
                    </button>
                </div>
                <nav className={`${open ? 'block' : 'hidden'} space-y-1 px-3 pb-4 lg:block lg:flex-1`}>
                    {navigation.map(renderLink)}
                    <p className="px-3 pt-4 pb-1 text-xs font-semibold tracking-wide text-emerald-300 uppercase">
                        Configurações
                    </p>
                    {settings.map(renderLink)}
                </nav>
                {user && (
                    <div className={`${open ? 'block' : 'hidden'} border-t border-emerald-800 px-5 py-4 lg:block`}>
                        <p className="truncate text-sm font-medium text-white">{user.name}</p>
                        <p className="truncate text-xs text-emerald-200">{user.email}</p>
                        <div className="mt-3 flex gap-4">
                            <Link
                                href="/perfil/senha"
                                onClick={() => setOpen(false)}
                                className="text-xs font-medium text-emerald-100 hover:text-white"
                            >
                                Alterar senha
                            </Link>
                            <button
                                type="button"
                                onClick={() => router.post('/logout')}
                                className="text-xs font-medium text-emerald-100 hover:text-white"
                            >
                                Sair
                            </button>
                        </div>
                    </div>
                )}
            </aside>

            <main className="flex-1 px-4 py-6 sm:px-8 lg:ml-60">
                <div className="mx-auto max-w-6xl">
                    {subscription && <SubscriptionBanner subscription={subscription} />}
                    {typeof success === 'string' && (
                        <div
                            role="status"
                            className="mb-4 rounded-md border border-emerald-200 bg-emerald-50 px-4 py-3 text-sm text-emerald-800"
                        >
                            {success}
                        </div>
                    )}
                    {typeof error === 'string' && (
                        <div
                            role="alert"
                            className="mb-4 rounded-md border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700"
                        >
                            {error}
                        </div>
                    )}
                    {children}
                </div>
            </main>
        </div>
    );
}

function days(count: number): string {
    return count === 1 ? '1 dia' : `${count} dias`;
}

function SubscriptionBanner({ subscription }: { subscription: Subscription }) {
    const { status, days_left, access_until, blocks_on } = subscription;

    let message: string;
    let tone = 'border-amber-200 bg-amber-50 text-amber-900';

    if (status === 'blocked') {
        message =
            'A assinatura venceu e o sistema está somente para consulta. Regularize o pagamento para voltar a registrar.';
        tone = 'border-red-200 bg-red-50 text-red-800';
    } else if (status === 'past_due') {
        message = `A assinatura venceu em ${date(access_until)}. Regularize até ${date(blocks_on)} para não perder o acesso para registrar.`;
    } else if (status === 'trial' && days_left <= 7) {
        message =
            days_left === 0
                ? 'O período de teste termina hoje.'
                : `O período de teste termina em ${days(days_left)}, em ${date(access_until)}.`;
        tone = 'border-sky-200 bg-sky-50 text-sky-900';
    } else {
        return null;
    }

    return (
        <div
            role="status"
            className={`mb-4 flex flex-wrap items-center justify-between gap-2 rounded-md border px-4 py-3 text-sm ${tone}`}
        >
            <span>{message}</span>
            <Link href="/assinatura" className="font-medium underline underline-offset-2">
                Ver assinatura
            </Link>
        </div>
    );
}
