import ContactForm from '../../components/ContactForm';
import type { Contact } from '../../types';

export default function Form({ customer }: { customer?: Contact }) {
    return <ContactForm singular="cliente" basePath="/clientes" contact={customer} />;
}
