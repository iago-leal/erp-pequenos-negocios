import { Head, Link, router, usePage } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

const navigation = [
    { href: '/', label: 'Painel' },
    { href: '/vendas', label: 'Vendas' },
    { href: '/produtos', label: 'Produtos' },
    { href: '/estoque', label: 'Estoque' },
    { href: '/financeiro', label: 'Financeiro' },
    { href: '/clientes', label: 'Clientes' },
    { href: '/fornecedores', label: 'Fornecedores' },
];

function isCurrent(url: string, href: string): boolean {
    const path = url.split('?')[0];

    return href === '/' ? path === '/' : path === href || path.startsWith(`${href}/`);
}

export default function AppLayout({ title, children }: { title: string; children: ReactNode }) {
    const page = usePage();
    const { success, error } = page.flash;
    const user = page.props.auth.user;
    const [open, setOpen] = useState(false);

    const links = navigation.map((item) => (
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
    ));

    return (
        <div className="min-h-screen bg-zinc-50 text-zinc-900 lg:flex">
            <Head title={`${title} · ${page.props.name}`} />

            <aside className="bg-emerald-900 lg:fixed lg:inset-y-0 lg:flex lg:w-60 lg:flex-col">
                <div className="flex items-center justify-between px-5 py-4">
                    <Link href="/" className="text-lg font-semibold text-white">
                        {page.props.name}
                    </Link>
                    <button
                        type="button"
                        onClick={() => setOpen(!open)}
                        className="rounded-md px-2 py-1 text-sm text-emerald-50 ring-1 ring-emerald-700 lg:hidden"
                    >
                        Menu
                    </button>
                </div>
                <nav className={`${open ? 'block' : 'hidden'} space-y-1 px-3 pb-4 lg:block lg:flex-1`}>{links}</nav>
                {user && (
                    <div className={`${open ? 'block' : 'hidden'} border-t border-emerald-800 px-5 py-4 lg:block`}>
                        <p className="truncate text-sm font-medium text-white">{user.name}</p>
                        <p className="truncate text-xs text-emerald-200">{user.email}</p>
                        <button
                            type="button"
                            onClick={() => router.post('/logout')}
                            className="mt-3 text-xs font-medium text-emerald-100 hover:text-white"
                        >
                            Sair
                        </button>
                    </div>
                )}
            </aside>

            <main className="flex-1 px-4 py-6 sm:px-8 lg:ml-60">
                <div className="mx-auto max-w-6xl">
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
