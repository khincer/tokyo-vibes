export interface OrderLine {
    product_name: string;
    variant_name: string | null;
    unit_price_cents: number;
    quantity: number;
    line_total_cents: number;
    image_url?: string | null;
}

export interface ConfirmationProps {
    order: {
        order_number: string;
        total_cents: number;
        status: 'pending' | 'confirmed' | 'dispatched' | 'completed' | 'cancelled';
        currency: string;
        placed_on: string;
        phone_hint: string;
    };
    items: OrderLine[];
    whatsAppUrl: string | null;
    receiptUrl: string | null;
}
