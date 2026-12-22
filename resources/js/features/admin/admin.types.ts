export const orderStatusLabels = {
    pending: 'Pending',
    confirmed: 'Confirmed',
    dispatched: 'Dispatched',
    completed: 'Completed',
    cancelled: 'Cancelled',
} as const;

export type OrderStatus = keyof typeof orderStatusLabels;

export interface OrderSummary {
    id: number;
    order_number: string;
    customer_name: string;
    status: OrderStatus;
    currency: string;
    total_cents: number;
    created_at: string;
}

export type OpenOrderStatus = 'pending' | 'confirmed' | 'dispatched';

export type OrderBoard = Record<OpenOrderStatus, OrderSummary[]>;

export interface AdminOrdersProps {
    orders: OrderSummary[];
    counts: Record<OrderStatus, number>;
    filters: { status: OrderStatus | ''; search: string };
    pagination: { page: number; last_page: number; total: number; from: number; to: number };
}

export interface OrderDetail extends OrderSummary {
    customer_phone: string;
    delivery_address: string;
    notes: string | null;
}

export interface OrderItem {
    product_name: string;
    variant_name: string | null;
    unit_price_cents: number;
    quantity: number;
    line_total_cents: number;
}

export interface AdminVariant {
    id: number;
    name: string;
    sort_order: number;
    is_active: boolean;
}

export interface AdminProduct {
    id: number;
    name: string;
    slug: string;
    description: string;
    price_cents: number;
    category: string;
    requires_variant: boolean;
    is_active: boolean;
    image_path: string | null;
    variants: AdminVariant[];
    collection_ids: number[];
}

export interface AdminCollection {
    id: number;
    name: string;
    slug: string;
    description: string;
    image_path: string | null;
    highlight_image_url?: string | null;
    background_images: string[];
    product_count: number;
    is_active: boolean;
}

export interface AdminProductsProps {
    products: AdminProduct[];
    currency: string;
    collections: AdminCollection[];
    filters: {
        search: string | null;
        collection: string | null;
        status: string | null;
        sort: string | null;
    };
    pagination: { page: number; last_page: number; total: number; from: number; to: number };
    counts: { all: number; active: number; inactive: number };
}

export interface AdminSlide {
    id: number;
    title: string;
    description: string;
    product_id: number | null;
    collection_id: number | null;
    sort_order: number;
    is_active: boolean;
}

export type AdminSlideTarget = Pick<AdminCollection, 'id' | 'name' | 'is_active' | 'image_path'>;
