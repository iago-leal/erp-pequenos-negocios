import ContactIndex from '../../components/ContactIndex';
import type { Contact, Paginated } from '../../types';

export default function Index({
    suppliers,
    filters,
}: {
    suppliers: Paginated<Contact>;
    filters: { search: string | null };
}) {
    return (
        <ContactIndex
            title="Fornecedores"
            singular="fornecedor"
            basePath="/fornecedores"
            contacts={suppliers}
            search={filters.search}
        />
    );
}
