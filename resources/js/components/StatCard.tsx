export default function StatCard({
    label,
    value,
    detail,
    tone = 'neutral',
}: {
    label: string;
    value: string;
    detail?: string;
    tone?: 'neutral' | 'positive' | 'negative';
}) {
    const colors = {
        neutral: 'text-zinc-900',
        positive: 'text-emerald-700',
        negative: 'text-red-700',
    };

    return (
        <div className="rounded-lg border border-zinc-200 bg-white p-4 shadow-sm">
            <p className="text-sm text-zinc-500">{label}</p>
            <p className={`mt-1 text-2xl font-semibold tabular-nums ${colors[tone]}`}>{value}</p>
            {detail && <p className="mt-1 text-xs text-zinc-500">{detail}</p>}
        </div>
    );
}
