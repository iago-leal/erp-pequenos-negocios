import { Form, Link } from '@inertiajs/react';

import { Input, Select } from '../../components/Field';
import PageHeader from '../../components/PageHeader';
import AppLayout from '../../layouts/AppLayout';
import { roles } from '../../lib/format';
import { button, card } from '../../lib/ui';

export default function TeamCreate() {
    return (
        <AppLayout title="Adicionar pessoa">
            <PageHeader
                title="Adicionar pessoa"
                description="Informe uma senha provisória e repasse-a à pessoa, que poderá entrar em seguida."
            />

            <Form
                action="/equipe"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className={`${card} grid gap-4 p-6 sm:grid-cols-2`}
            >
                {({ errors, processing }) => (
                    <>
                        <Input label="Nome" name="name" required error={errors.name} />
                        <Input label="E-mail" name="email" type="email" required error={errors.email} />
                        <Select
                            label="Perfil"
                            name="role"
                            defaultValue="member"
                            hint="O responsável também gerencia a equipe e os dados da empresa."
                            error={errors.role}
                        >
                            {Object.entries(roles).map(([value, label]) => (
                                <option key={value} value={value}>
                                    {label}
                                </option>
                            ))}
                        </Select>
                        <div className="hidden sm:block" />
                        <Input
                            label="Senha provisória"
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
                        <div className="flex gap-2 sm:col-span-2">
                            <button type="submit" disabled={processing} className={button.primary}>
                                Adicionar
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
