const emptyDraft = { customer_name: '', customer_phone: '', delivery_address: '', notes: '' };

// Module state: the checkout dialog is remounted on every page visit.
export const checkoutDraft = { ...emptyDraft };

export function clearCheckoutDraft() {
    Object.assign(checkoutDraft, emptyDraft);
}
