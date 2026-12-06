import { Form, Link, router } from '@inertiajs/react';

import AppLayout from '../layouts/AppLayout';
import { button, table } from '../lib/ui';
import type { Contact, Paginated } from '../types';
import EmptyRow from './EmptyRow';
import PageHeader from './PageHeader';
import Pagination from './Pagination';

interface Props {
    title: string;
    singular: string;
    basePath: string;
    contacts: Paginated<Contact>;
    search: string | null;
}

export default function ContactIndex({ title, singular, basePath, contacts, search }: Props) {
    function destroy(contact: Contact) {
        if (confirm(`Excluir ${contact.name}?`)) {
            router.delete(`${basePath}/${contact.id}`);
        }
    }

    return (
        <AppLayout title={title}>
            <PageHeader
                title={title}
                actions={
                    <Link href={`${basePath}/novo`} className={button.primary}>
                        Novo {singular}
                    </Link>
                }
            />

            <Form action={basePath} method="get" className="mb-4 flex gap-2">
                <input
                    name="search"
                    defaultValue={search ?? ''}
                    placeholder="Buscar por nome, documento ou e-mail"
                    className="w-full max-w-md rounded-md border border-zinc-300 px-3 py-2 text-sm shadow-sm"
                />
                <button type="submit" className={button.secondary}>
                    Buscar
                </button>
            </Form>

            <div className={table.wrapper}>
                <table className={table.table}>
                    <thead className={table.head}>
                        <tr>
                            <th className={table.th}>Nome</th>
                            <th className={table.th}>CPF/CNPJ</th>
                            <th className={table.th}>Telefone</th>
                            <th className={table.th}>E-mail</th>
                            <th className={table.th} />
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-zinc-100">
                        {contacts.data.length === 0 && <EmptyRow columns={5} message="Nenhum cadastro encontrado." />}
                        {contacts.data.map((contact) => (
                            <tr key={contact.id} className={table.row}>
                                <td className={`${table.td} font-medium text-zinc-900`}>{contact.name}</td>
                                <td className={table.td}>{contact.document ?? '—'}</td>
                                <td className={table.td}>{contact.phone ?? '—'}</td>
                                <td className={table.td}>{contact.email ?? '—'}</td>
                                <td className={`${table.td} text-right whitespace-nowrap`}>
                                    <Link href={`${basePath}/${contact.id}/editar`} className={button.link}>
                                        Editar
                                    </Link>
                                    <button
                                        type="button"
                                        onClick={() => destroy(contact)}
                                        className={`${button.linkDanger} ml-4`}
                                    >
                                        Excluir
                                    </button>
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>

            <Pagination page={contacts} />
        </AppLayout>
    );
}
