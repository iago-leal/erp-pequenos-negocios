import { Form, Link } from '@inertiajs/react';

import { Input } from '../../components/Field';
import AuthLayout from '../../layouts/AuthLayout';
import { button } from '../../lib/ui';

export default function ResetPassword({ token, email, valid }: { token: string; email: string; valid: boolean }) {
    if (!valid) {
        return (
            <AuthLayout
                title="Link expirado"
                description="Este link de redefinição é inválido, já foi usado ou expirou."
            >
                <div className="space-y-4 rounded-lg border border-zinc-200 bg-white p-6 text-sm text-zinc-600 shadow-sm">
                    <p>Cada link vale por 60 minutos e funciona uma única vez. Peça um novo para continuar.</p>
                    <Link href="/esqueci-a-senha" className={`${button.primary} w-full`}>
                        Pedir novo link
                    </Link>
                </div>
            </AuthLayout>
        );
    }

    return (
        <AuthLayout title="Redefinir senha" description="Escolha a nova senha da sua conta.">
            <Form
                action="/redefinir-senha"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="space-y-4 rounded-lg border border-zinc-200 bg-white p-6 shadow-sm"
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="token" value={token} />
                        <Input
                            label="E-mail"
                            name="email"
                            type="email"
                            autoComplete="username"
                            value={email}
                            readOnly
                            error={errors.email}
                        />
                        <Input
                            label="Nova senha"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            autoFocus
                            hint="Pelo menos 8 caracteres."
                            required
                            error={errors.password}
                        />
                        <Input
                            label="Confirme a nova senha"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password_confirmation}
                        />
                        <button type="submit" disabled={processing} className={`${button.primary} w-full`}>
                            Redefinir senha
                        </button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
