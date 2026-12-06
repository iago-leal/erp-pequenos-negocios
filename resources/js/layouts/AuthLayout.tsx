import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

export default function AuthLayout({
    title,
    description,
    children,
}: {
    title: string;
    description: string;
    children: ReactNode;
}) {
    const page = usePage();
    const { name } = page.props;
    const { success } = page.flash;

    return (
        <div className="flex min-h-screen items-center justify-center bg-zinc-50 px-4 py-10">
            <Head title={`${title} · ${name}`} />
            <div className="w-full max-w-sm">
                <h1 className="mb-1 text-center text-2xl font-semibold text-emerald-900">{name}</h1>
                <p className="mb-6 text-center text-sm text-zinc-500">{description}</p>
                {success && (
                    <div
                        role="status"
                        className="mb-4 rounded-md border border-emerald-200 bg-emerald-50 px-4 py-3 text-sm text-emerald-800"
                    >
                        {success}
                    </div>
                )}
                {children}
            </div>
        </div>
    );
}
