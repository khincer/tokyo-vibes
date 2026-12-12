export interface OrderLine {
    product_name: string;
    variant_name: string | null;
    unit_price_cents: number;
    quantity: number;
    line_total_cents: number;
}

export interface ConfirmationProps {
    order: {
        order_number: string;
        total_cents: number;
        status: 'pending' | 'confirmed' | 'dispatched' | 'completed' | 'cancelled';
        currency: string;
    };
    items: OrderLine[];
    whatsAppUrl: string | null;
    receiptUrl: string | null;
}
