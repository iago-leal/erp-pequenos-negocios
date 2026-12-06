import ContactIndex from '../../components/ContactIndex';
import type { Contact, Paginated } from '../../types';

export default function Index({
    customers,
    filters,
}: {
    customers: Paginated<Contact>;
    filters: { search: string | null };
}) {
    return (
        <ContactIndex
            title="Clientes"
            singular="cliente"
            basePath="/clientes"
            contacts={customers}
            search={filters.search}
        />
    );
}
