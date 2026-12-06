import { Link, router, usePage } from '@inertiajs/react';

import Badge from '../../components/Badge';
import PageHeader from '../../components/PageHeader';
import AppLayout from '../../layouts/AppLayout';
import { roles } from '../../lib/format';
import { button, table } from '../../lib/ui';
import type { User } from '../../types';

export default function TeamIndex({ members }: { members: User[] }) {
    const current = usePage().props.auth.user;
    const canManage = current?.role === 'owner';

    function remove(member: User) {
        if (confirm(`Remover ${member.name} da equipe? Essa pessoa perderá o acesso ao sistema.`)) {
            router.delete(`/equipe/${member.id}`);
        }
    }

    return (
        <AppLayout title="Equipe">
            <PageHeader
                title="Equipe"
                description="Pessoas com acesso aos dados da empresa."
                actions={
                    canManage && (
                        <Link href="/equipe/nova-pessoa" className={button.primary}>
                            Adicionar pessoa
                        </Link>
                    )
                }
            />

            <div className={table.wrapper}>
                <table className={table.table}>
                    <thead className={table.head}>
                        <tr>
                            <th className={table.th}>Nome</th>
                            <th className={table.th}>E-mail</th>
                            <th className={table.th}>Perfil</th>
                            <th className={table.th} />
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-zinc-100">
                        {members.map((member) => (
                            <tr key={member.id} className={table.row}>
                                <td className={`${table.td} font-medium text-zinc-900`}>
                                    {member.name}
                                    {member.id === current?.id && (
                                        <span className="ml-2 text-xs text-zinc-500">(você)</span>
                                    )}
                                </td>
                                <td className={table.td}>{member.email}</td>
                                <td className={table.td}>
                                    <Badge tone={member.role === 'owner' ? 'green' : 'zinc'}>
                                        {roles[member.role]}
                                    </Badge>
                                </td>
                                <td className={`${table.td} text-right`}>
                                    {canManage && member.id !== current?.id && (
                                        <div className="flex justify-end gap-4">
                                            <Link href={`/equipe/${member.id}/senha`} className={button.link}>
                                                Redefinir senha
                                            </Link>
                                            <button
                                                type="button"
                                                onClick={() => remove(member)}
                                                className={button.linkDanger}
                                            >
                                                Remover
                                            </button>
                                        </div>
                                    )}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </AppLayout>
    );
}
