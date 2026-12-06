import type { ReactNode } from 'react';

const tones = {
    green: 'bg-emerald-50 text-emerald-800 ring-emerald-600/20',
    red: 'bg-red-50 text-red-700 ring-red-600/20',
    amber: 'bg-amber-50 text-amber-800 ring-amber-600/20',
    zinc: 'bg-zinc-100 text-zinc-700 ring-zinc-500/20',
    blue: 'bg-sky-50 text-sky-800 ring-sky-600/20',
};

export default function Badge({ tone, children }: { tone: keyof typeof tones; children: ReactNode }) {
    return (
        <span
            className={`inline-flex items-center rounded-full px-2 py-0.5 text-xs font-medium ring-1 ring-inset ${tones[tone]}`}
        >
            {children}
        </span>
    );
}
