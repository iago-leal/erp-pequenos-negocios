import type {
    ChargeMethod,
    ChargeStatus,
    EntryKind,
    MovementKind,
    PaymentMethod,
    Plan,
    Role,
    SaleStatus,
    SubscriptionStatus,
} from '../types';

const currency = new Intl.NumberFormat('pt-BR', { style: 'currency', currency: 'BRL' });
const number = new Intl.NumberFormat('pt-BR', { maximumFractionDigits: 3 });

export function money(value: string | number | null | undefined): string {
    return currency.format(Number(value ?? 0));
}

export function quantity(value: string | number | null | undefined, unit?: string): string {
    const formatted = number.format(Number(value ?? 0));

    return unit ? `${formatted} ${unit}` : formatted;
}

export function date(value: string | null | undefined): string {
    if (!value) {
        return '—';
    }

    const [year, month, day] = value.slice(0, 10).split('-');

    return `${day}/${month}/${year}`;
}

export function dateTime(value: string): string {
    return new Date(value).toLocaleString('pt-BR', { dateStyle: 'short', timeStyle: 'short' });
}

export const paymentMethods: Record<PaymentMethod, string> = {
    cash: 'Dinheiro',
    pix: 'Pix',
    debit_card: 'Cartão de débito',
    credit_card: 'Cartão de crédito',
    bank_slip: 'Boleto',
    store_credit: 'Fiado',
};

export const paidOnSale: PaymentMethod[] = ['cash', 'pix', 'debit_card'];

export const saleStatuses: Record<SaleStatus, string> = {
    completed: 'Concluída',
    cancelled: 'Cancelada',
};

export const movementKinds: Record<MovementKind, string> = {
    entry: 'Entrada',
    exit: 'Saída',
    adjustment: 'Ajuste de inventário',
    sale: 'Venda',
    sale_cancellation: 'Cancelamento de venda',
};

export const entryKinds: Record<EntryKind, string> = {
    receivable: 'A receber',
    payable: 'A pagar',
};

export const roles: Record<Role, string> = {
    owner: 'Responsável',
    member: 'Equipe',
};

export const subscriptionStatuses: Record<SubscriptionStatus, string> = {
    trial: 'Em teste',
    active: 'Ativa',
    past_due: 'Pagamento pendente',
    blocked: 'Bloqueada',
};

export const plans: Record<Plan, string> = {
    monthly: 'Mensal',
    annual: 'Anual',
};

export const chargeMethods: Record<ChargeMethod, string> = {
    pix: 'Pix',
    boleto: 'Boleto',
    card: 'Cartão de crédito',
};

export const chargeStatuses: Record<ChargeStatus, string> = {
    pending: 'Aguardando pagamento',
    paid: 'Pago',
    failed: 'Não concluído',
};

export function cents(value: number): string {
    return money(value / 100);
}
