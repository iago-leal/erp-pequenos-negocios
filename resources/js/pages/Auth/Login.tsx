import { Form, Head, Link, usePage } from '@inertiajs/react';

import { Input } from '../../components/Field';
import { button } from '../../lib/ui';

export default function Login() {
    const { name } = usePage().props;

    return (
        <div className="flex min-h-screen items-center justify-center bg-zinc-50 px-4">
            <Head title={`Entrar · ${name}`} />
            <div className="w-full max-w-sm">
                <h1 className="mb-1 text-center text-2xl font-semibold text-emerald-900">{name}</h1>
                <p className="mb-6 text-center text-sm text-zinc-500">Entre com seu e-mail e senha.</p>
                <Form
                    action="/login"
                    method="post"
                    resetOnError={['password']}
                    className="space-y-4 rounded-lg border border-zinc-200 bg-white p-6 shadow-sm"
                >
                    {({ errors, processing }) => (
                        <>
                            <Input
                                label="E-mail"
                                name="email"
                                type="email"
                                autoComplete="email"
                                autoFocus
                                required
                                error={errors.email}
                            />
                            <Input
                                label="Senha"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                                error={errors.password}
                            />
                            <label className="flex items-center gap-2 text-sm text-zinc-600">
                                <input type="checkbox" name="remember" value="1" className="rounded border-zinc-300" />
                                Manter conectado
                            </label>
                            <button type="submit" disabled={processing} className={`${button.primary} w-full`}>
                                Entrar
                            </button>
                        </>
                    )}
                </Form>
                <p className="mt-4 text-center text-sm text-zinc-600">
                    Ainda não tem conta?{' '}
                    <Link href="/cadastro" className={button.link}>
                        Cadastre sua empresa
                    </Link>
                </p>
            </div>
        </div>
    );
}
