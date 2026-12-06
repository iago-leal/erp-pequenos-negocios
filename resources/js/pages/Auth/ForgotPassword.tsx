import { Form, Link } from '@inertiajs/react';

import { Input } from '../../components/Field';
import AuthLayout from '../../layouts/AuthLayout';
import { button } from '../../lib/ui';

export default function ForgotPassword() {
    return (
        <AuthLayout
            title="Esqueci a senha"
            description="Informe o e-mail da sua conta para receber um link de redefinição de senha."
        >
            <Form
                action="/esqueci-a-senha"
                method="post"
                resetOnSuccess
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
                        <button type="submit" disabled={processing} className={`${button.primary} w-full`}>
                            Enviar link
                        </button>
                    </>
                )}
            </Form>
            <p className="mt-4 text-center text-sm text-zinc-600">
                <Link href="/login" className={button.link}>
                    Voltar para o login
                </Link>
            </p>
        </AuthLayout>
    );
}
