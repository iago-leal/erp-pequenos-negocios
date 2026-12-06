import { Form, Link } from '@inertiajs/react';

import { Input } from '../../components/Field';
import AuthLayout from '../../layouts/AuthLayout';
import { button } from '../../lib/ui';

export default function Login() {
    return (
        <AuthLayout title="Entrar" description="Entre com seu e-mail e senha.">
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
                        <div className="flex items-center justify-between gap-2">
                            <label className="flex items-center gap-2 text-sm text-zinc-600">
                                <input type="checkbox" name="remember" value="1" className="rounded border-zinc-300" />
                                Manter conectado
                            </label>
                            <Link href="/esqueci-a-senha" className={button.link}>
                                Esqueci a senha
                            </Link>
                        </div>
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
        </AuthLayout>
    );
}
