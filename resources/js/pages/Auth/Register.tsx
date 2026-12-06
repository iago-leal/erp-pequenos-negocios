import { Form, Head, Link, usePage } from '@inertiajs/react';

import { Input } from '../../components/Field';
import { button } from '../../lib/ui';

export default function Register() {
    const { name } = usePage().props;

    return (
        <div className="flex min-h-screen items-center justify-center bg-zinc-50 px-4 py-10">
            <Head title={`Cadastrar empresa · ${name}`} />
            <div className="w-full max-w-md">
                <h1 className="mb-1 text-center text-2xl font-semibold text-emerald-900">{name}</h1>
                <p className="mb-6 text-center text-sm text-zinc-500">
                    Cadastre sua empresa e comece a registrar vendas, estoque e contas.
                </p>
                <Form
                    action="/cadastro"
                    method="post"
                    resetOnError={['password', 'password_confirmation']}
                    className="space-y-4 rounded-lg border border-zinc-200 bg-white p-6 shadow-sm"
                >
                    {({ errors, processing }) => (
                        <>
                            <Input
                                label="Nome da empresa"
                                name="company_name"
                                autoComplete="organization"
                                autoFocus
                                required
                                error={errors.company_name}
                            />
                            <Input label="Seu nome" name="name" autoComplete="name" required error={errors.name} />
                            <Input
                                label="E-mail"
                                name="email"
                                type="email"
                                autoComplete="email"
                                required
                                error={errors.email}
                            />
                            <Input
                                label="Senha"
                                name="password"
                                type="password"
                                autoComplete="new-password"
                                hint="Pelo menos 8 caracteres."
                                required
                                error={errors.password}
                            />
                            <Input
                                label="Confirme a senha"
                                name="password_confirmation"
                                type="password"
                                autoComplete="new-password"
                                required
                                error={errors.password_confirmation}
                            />
                            <button type="submit" disabled={processing} className={`${button.primary} w-full`}>
                                Cadastrar empresa
                            </button>
                        </>
                    )}
                </Form>
                <p className="mt-4 text-center text-sm text-zinc-600">
                    Já tem conta?{' '}
                    <Link href="/login" className={button.link}>
                        Entrar
                    </Link>
                </p>
            </div>
        </div>
    );
}
