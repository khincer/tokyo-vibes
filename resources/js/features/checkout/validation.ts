/** Keeps digits only, and drops a pasted Nicaraguan country code. */
export function phoneDigits(input: string): string {
    const digits = input.replace(/\D/g, '');
    const local = digits.length === 11 && digits.startsWith('505') ? digits.slice(3) : digits;
    return local.slice(0, 8);
}

interface Delivery {
    customer_name: string;
    customer_phone: string;
    delivery_address: string;
}

/** Mirrors the server rules, so the shopper hears about them before the review step. */
export function deliveryErrors(delivery: Delivery): Partial<Delivery> {
    const errors: Partial<Delivery> = {};
    const phone = delivery.customer_phone;
    if ((delivery.customer_name.match(/\p{L}/gu)?.length ?? 0) < 2) {
        errors.customer_name = 'Enter your name.';
    }
    if (!/^\d{8}$/.test(phone) || /^(\d)\1{7}$/.test(phone) || ['12345678', '87654321'].includes(phone)) {
        errors.customer_phone = 'Enter a valid 8-digit phone number.';
    }
    if (delivery.delivery_address.trim().length < 10) {
        errors.delivery_address = 'Enter an address we can deliver to (at least 10 characters).';
    }
    return errors;
}
