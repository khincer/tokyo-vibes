export const cartOpenEvent = 'store:open-cart';

export const overlayHeaders = { 'X-Store-Overlay': '1' };

export function openStoreCart() {
    document.dispatchEvent(new Event(cartOpenEvent));
}
