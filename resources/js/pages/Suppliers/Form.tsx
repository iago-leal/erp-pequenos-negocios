import ContactForm from '../../components/ContactForm';
import type { Contact } from '../../types';

export default function Form({ supplier }: { supplier?: Contact }) {
    return <ContactForm singular="fornecedor" basePath="/fornecedores" contact={supplier} />;
}
