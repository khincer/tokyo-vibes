import type { CartProps } from '../cart/cart.types';

export interface CheckoutReview extends CartProps {
    checkoutKey: string | null;
}
