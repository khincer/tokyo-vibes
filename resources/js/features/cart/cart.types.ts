export interface CartItem {
    item_key: string;
    product_name: string;
    variant_name: string | null;
    unit_price_cents: number;
    quantity: number;
    line_total_cents: number;
    image_url: string | null;
}

export interface CartProps {
    items: CartItem[];
    totalCents: number;
    currency: string;
    unavailableCount: number;
    status?: string | null;
}
