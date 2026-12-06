import { Form, Link } from '@inertiajs/react';

import AppLayout from '../layouts/AppLayout';
import { button, card } from '../lib/ui';
import type { Contact } from '../types';
import { Input, Textarea } from './Field';
import PageHeader from './PageHeader';

interface Props {
    singular: string;
    basePath: string;
    contact?: Contact;
}

export default function ContactForm({ singular, basePath, contact }: Props) {
    const title = contact ? `Editar ${singular}` : `Novo ${singular}`;

    return (
        <AppLayout title={title}>
            <PageHeader title={title} />

            <Form
                action={contact ? `${basePath}/${contact.id}` : basePath}
                method={contact ? 'put' : 'post'}
                className={`${card} grid gap-4 p-6 sm:grid-cols-2`}
            >
                {({ errors, processing }) => (
                    <>
                        <Input
                            label="Nome"
                            name="name"
                            defaultValue={contact?.name}
                            required
                            error={errors.name}
                            className="sm:col-span-2"
                        />
                        <Input
                            label="CPF/CNPJ"
                            name="document"
                            defaultValue={contact?.document ?? ''}
                            error={errors.document}
                        />
                        <Input
                            label="Telefone"
                            name="phone"
                            type="tel"
                            defaultValue={contact?.phone ?? ''}
                            error={errors.phone}
                        />
                        <Input
                            label="E-mail"
                            name="email"
                            type="email"
                            defaultValue={contact?.email ?? ''}
                            error={errors.email}
                        />
                        <Input
                            label="Endereço"
                            name="address"
                            defaultValue={contact?.address ?? ''}
                            error={errors.address}
                        />
                        <Textarea
                            label="Observações"
                            name="notes"
                            defaultValue={contact?.notes ?? ''}
                            error={errors.notes}
                            className="sm:col-span-2"
                        />
                        <div className="flex gap-2 sm:col-span-2">
                            <button type="submit" disabled={processing} className={button.primary}>
                                Salvar
                            </button>
                            <Link href={basePath} className={button.secondary}>
                                Cancelar
                            </Link>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
