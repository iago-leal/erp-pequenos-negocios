import type { InputHTMLAttributes, ReactNode, SelectHTMLAttributes, TextareaHTMLAttributes } from 'react';

const control =
    'block w-full rounded-md border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900 shadow-sm focus:border-emerald-600 focus:ring-2 focus:ring-emerald-600/20 focus:outline-none aria-invalid:border-red-500';

interface FieldProps {
    label: string;
    error?: string;
    hint?: string;
    className?: string;
    children: ReactNode;
}

export function Field({ label, error, hint, className, children }: FieldProps) {
    return (
        <label className={`flex flex-col gap-1.5 ${className ?? ''}`}>
            <span className="text-sm font-medium text-zinc-700">{label}</span>
            {children}
            {hint && !error && <span className="text-xs text-zinc-500">{hint}</span>}
            {error && <span className="text-xs text-red-600">{error}</span>}
        </label>
    );
}

type Labeled = { label: string; error?: string; hint?: string; className?: string };

export function Input({ label, error, hint, className, ...props }: Labeled & InputHTMLAttributes<HTMLInputElement>) {
    return (
        <Field label={label} error={error} hint={hint} className={className}>
            <input {...props} aria-invalid={error ? true : undefined} className={control} />
        </Field>
    );
}

export function Select({
    label,
    error,
    hint,
    className,
    children,
    ...props
}: Labeled & SelectHTMLAttributes<HTMLSelectElement>) {
    return (
        <Field label={label} error={error} hint={hint} className={className}>
            <select {...props} aria-invalid={error ? true : undefined} className={control}>
                {children}
            </select>
        </Field>
    );
}

export function Textarea({
    label,
    error,
    hint,
    className,
    ...props
}: Labeled & TextareaHTMLAttributes<HTMLTextAreaElement>) {
    return (
        <Field label={label} error={error} hint={hint} className={className}>
            <textarea rows={3} {...props} aria-invalid={error ? true : undefined} className={control} />
        </Field>
    );
}
