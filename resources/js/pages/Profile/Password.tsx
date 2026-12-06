import { Form } from '@inertiajs/react';

import { Input } from '../../components/Field';
import PageHeader from '../../components/PageHeader';
import AppLayout from '../../layouts/AppLayout';
import { button, card } from '../../lib/ui';

export default function ProfilePassword() {
    return (
        <AppLayout title="Alterar senha">
            <PageHeader
                title="Alterar senha"
                description="Ao trocar a senha, as outras sessões abertas com a sua conta são encerradas."
            />

            <Form
                action="/perfil/senha"
                method="put"
                resetOnSuccess
                resetOnError
                className={`${card} grid max-w-xl gap-4 p-6`}
            >
                {({ errors, processing }) => (
                    <>
                        <Input
                            label="Senha atual"
                            name="current_password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.current_password}
                        />
                        <Input
                            label="Nova senha"
                            name="password"
                            type="password"
                            autoComplete="new-password"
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
                        <div>
                            <button type="submit" disabled={processing} className={button.primary}>
                                Alterar senha
                            </button>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
