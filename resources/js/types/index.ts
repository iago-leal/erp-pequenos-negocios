export type Role = 'owner' | 'member';

export interface User {
    id: number;
    company_id: number;
    name: string;
    email: string;
    role: Role;
}

export interface Company {
    id: number;
    name: string;
    document: string | null;
}

export type SubscriptionStatus = 'trial' | 'active' | 'past_due' | 'blocked';

export interface Subscription {
    status: SubscriptionStatus;
    access_until: string;
    blocks_on: string;
    days_left: number;
    read_only: boolean;
}

export interface Contact {
    id: number;
    name: string;
    document: string | null;
    email: string | null;
    phone: string | null;
    address: string | null;
    notes: string | null;
}

export interface Product {
    id: number;
    name: string;
    sku: string | null;
    unit: string;
    price: string;
    cost: string;
    stock: string;
    min_stock: string;
    active: boolean;
}

export type MovementKind = 'entry' | 'exit' | 'adjustment' | 'sale' | 'sale_cancellation';

export interface StockMovement {
    id: number;
    product_id: number;
    supplier_id: number | null;
    sale_id: number | null;
    kind: MovementKind;
    quantity: string;
    unit_cost: string | null;
    notes: string | null;
    created_at: string;
    product?: Product;
    supplier?: Contact | null;
}

export type SaleStatus = 'completed' | 'cancelled';

export type PaymentMethod = 'cash' | 'pix' | 'debit_card' | 'credit_card' | 'bank_slip' | 'store_credit';

export interface SaleItem {
    id: number;
    product_id: number;
    quantity: string;
    unit_price: string;
    total: string;
    product?: Product;
}

export interface Sale {
    id: number;
    customer_id: number | null;
    status: SaleStatus;
    sold_on: string;
    subtotal: string;
    discount: string;
    total: string;
    payment_method: PaymentMethod;
    notes: string | null;
    created_at: string;
    customer?: Contact | null;
    items?: SaleItem[];
}

export type EntryKind = 'receivable' | 'payable';

export interface FinancialEntry {
    id: number;
    kind: EntryKind;
    description: string;
    amount: string;
    due_on: string;
    paid_on: string | null;
    customer_id: number | null;
    supplier_id: number | null;
    sale_id: number | null;
    notes: string | null;
    customer?: Contact | null;
    supplier?: Contact | null;
}

export interface PaginationLink {
    url: string | null;
    label: string;
    active: boolean;
}

export interface Paginated<T> {
    data: T[];
    links: PaginationLink[];
    total: number;
    from: number | null;
    to: number | null;
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        flashDataType: {
            success?: string;
            error?: string;
        };
        sharedPageProps: {
            name: string;
            auth: { user: User | null; company: Company | null; subscription: Subscription | null };
        };
    }
}

export type Plan = 'monthly' | 'annual';

export type ChargeMethod = 'pix' | 'boleto' | 'card';

export type ChargeStatus = 'pending' | 'paid' | 'failed';

export interface SubscriptionCharge {
    id: number;
    plan: Plan;
    method: ChargeMethod;
    status: ChargeStatus;
    amount_cents: number;
    months: number;
    pix_emv: string | null;
    pix_qrcode: string | null;
    boleto_url: string | null;
    boleto_line: string | null;
    paid_at: string | null;
    created_at: string;
}
