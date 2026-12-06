import { Link } from '@inertiajs/react';

import type { Paginated } from '../types';

function label(text: string): string {
    if (text.includes('Previous')) {
        return '‹ Anterior';
    }

    if (text.includes('Next')) {
        return 'Próxima ›';
    }

    return text;
}

export default function Pagination<T>({ page }: { page: Paginated<T> }) {
    if (page.links.length <= 3) {
        return null;
    }

    return (
        <nav className="mt-4 flex flex-wrap items-center justify-between gap-3 text-sm text-zinc-600">
            <span>
                {page.from}–{page.to} de {page.total}
            </span>
            <div className="flex flex-wrap gap-1">
                {page.links.map((link, index) =>
                    link.url ? (
                        <Link
                            key={index}
                            href={link.url}
                            preserveScroll
                            className={`rounded-md px-3 py-1.5 ${link.active ? 'bg-emerald-700 text-white' : 'border border-zinc-200 bg-white hover:bg-zinc-50'}`}
                        >
                            {label(link.label)}
                        </Link>
                    ) : (
                        <span key={index} className="px-3 py-1.5 text-zinc-400">
                            {label(link.label)}
                        </span>
                    ),
                )}
            </div>
        </nav>
    );
}
