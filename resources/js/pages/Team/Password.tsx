import { Form, Link } from '@inertiajs/react';

import { Input } from '../../components/Field';
import PageHeader from '../../components/PageHeader';
import AppLayout from '../../layouts/AppLayout';
import { button, card } from '../../lib/ui';
import type { User } from '../../types';

export default function TeamPassword({ member }: { member: User }) {
    return (
        <AppLayout title={`Redefinir senha de ${member.name}`}>
            <PageHeader
                title="Redefinir senha"
                description={`Defina uma nova senha para ${member.name} (${member.email}). As sessões abertas com essa conta são encerradas, e a pessoa passa a entrar com a nova senha.`}
            />

            <Form
                action={`/equipe/${member.id}/senha`}
                method="put"
                resetOnError
                className={`${card} grid max-w-xl gap-4 p-6`}
            >
                {({ errors, processing }) => (
                    <>
                        <Input
                            label="Nova senha"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            hint="Pelo menos 8 caracteres. Peça à pessoa que troque a senha no primeiro acesso."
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
                        <div className="flex items-center gap-3">
                            <button type="submit" disabled={processing} className={button.primary}>
                                Redefinir senha
                            </button>
                            <Link href="/equipe" className={button.secondary}>
                                Cancelar
                            </Link>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
