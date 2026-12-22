<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed, nextTick, onBeforeUnmount, onMounted, ref, useId, watch } from 'vue';
import { formatMoney } from '../../lib/format-money';
import CheckoutModal from '../checkout/CheckoutModal.vue';
import { acknowledgeAdd, justAdded } from './cart-overlay';
import CartLineEditor from './CartLineEditor.vue';
import type { CartProps } from './cart.types';

const id = useId();
const root = ref<HTMLElement | null>(null);
const trigger = ref<HTMLButtonElement | null>(null);
const heading = ref<HTMLElement | null>(null);
const cartOpen = ref(false);
const checkoutOpen = ref(false);
const loading = ref(false);
const busy = ref(false);
const failed = ref(false);
const notice = ref('');
const cart = ref<CartProps>();
let pending: AbortController | undefined;
const page = usePage();
const count = computed(() => Number(page.props.cartCount ?? 0));

async function refreshCart(status?: string) {
    pending?.abort();
    const request = new AbortController();
    pending = request;
    loading.value = true;
    failed.value = false;
    notice.value = status ?? '';
    try {
        const response = await fetch('/cart', {
            cache: 'no-store',
            headers: { Accept: 'application/json' },
            signal: request.signal,
        });
        if (!response.ok || !response.headers.get('content-type')?.includes('application/json')) {
            throw new Error('Could not load cart');
        }
        const updated = (await response.json()) as CartProps;
        if (request.signal.aborted) return;
        cart.value = updated;
        if (!status && updated.unavailableCount > 0) {
            notice.value =
                updated.unavailableCount === 1 ? 'An unavailable item was removed.' : 'Unavailable items were removed.';
        }
    } catch {
        if (!request.signal.aborted) failed.value = true;
    } finally {
        if (!request.signal.aborted) loading.value = false;
    }
}

async function showCart() {
    if (checkoutOpen.value) return;
    cartOpen.value = true;
    void refreshCart();
    await nextTick();
    heading.value?.focus();
}

function closeCart(restoreFocus = false) {
    cartOpen.value = false;
    pending?.abort();
    loading.value = false;
    if (restoreFocus) trigger.value?.focus();
}

function cartChanged(status?: string) {
    if (cartOpen.value) void refreshCart(status);
}

function openCheckout() {
    closeCart();
    checkoutOpen.value = true;
}

function dismissOutside(event: PointerEvent) {
    if (cartOpen.value && event.target instanceof Node && !root.value?.contains(event.target)) closeCart();
}

function dismissOnEscape(event: KeyboardEvent) {
    if (event.key === 'Escape' && cartOpen.value) {
        event.preventDefault();
        closeCart(true);
    }
}

watch(checkoutOpen, (open) => {
    if (!open && !cartOpen.value) trigger.value?.focus();
});

onMounted(() => {
    document.addEventListener('pointerdown', dismissOutside);
    document.addEventListener('keydown', dismissOnEscape);
    const query = new URLSearchParams(window.location.search);
    if (query.get('checkout') === '1') openCheckout();
    else if (query.get('cart') === '1') void showCart();
});

onBeforeUnmount(() => {
    pending?.abort();
    acknowledgeAdd(false);
    document.removeEventListener('pointerdown', dismissOutside);
    document.removeEventListener('keydown', dismissOnEscape);
});
</script>

<template>
    <div ref="root">
        <button
            ref="trigger"
            type="button"
            :aria-expanded="cartOpen"
            :aria-controls="cartOpen ? id : undefined"
            class="inline-flex min-h-11 cursor-pointer items-center gap-1.5 rounded-lg px-2 text-sm font-semibold hover:bg-shop-tint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent aria-expanded:bg-shop-tint aria-expanded:text-shop-accent sm:px-3"
            @click="cartOpen ? closeCart(true) : showCart()"
        >
            <svg
                aria-hidden="true"
                viewBox="0 0 20 20"
                class="size-4"
                fill="none"
                stroke="currentColor"
                stroke-width="1.5"
            >
                <path d="M4 6h12l1 11H3L4 6Zm3 2V5a3 3 0 1 1 6 0v3" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
            Cart
            <span
                v-if="count"
                aria-hidden="true"
                class="grid h-5 min-w-5 place-items-center rounded-full bg-shop-accent px-1 text-xs font-semibold text-white tabular-nums"
                :class="{ 'motion-safe:animate-bump': justAdded }"
            >
                {{ count }}
            </span>
            <span v-if="count" class="sr-only">, {{ count }} {{ count === 1 ? 'item' : 'items' }}</span>
        </button>
        <span role="status" class="sr-only">{{ justAdded ? 'Added to cart' : '' }}</span>
        <!-- A closing drawer is inert so it cannot take clicks, focus or screen-reader attention. -->
        <Transition
            enter-active-class="motion-safe:transition-[opacity,translate] motion-safe:duration-180 motion-safe:ease-out"
            enter-from-class="motion-safe:-translate-y-2 motion-safe:opacity-0"
            leave-active-class="pointer-events-none motion-reduce:hidden motion-safe:transition-[opacity,translate] motion-safe:duration-140 motion-safe:ease-in"
            leave-to-class="motion-safe:-translate-y-2 motion-safe:opacity-0"
            @before-leave="(element) => element.setAttribute('inert', '')"
        >
            <section
                v-if="cartOpen"
                :id="id"
                :aria-labelledby="id + '-title'"
                class="absolute inset-x-4 top-full z-30 ml-auto flex max-h-[min(70dvh,36rem)] max-w-sm flex-col overflow-hidden rounded-xl border border-shop-line bg-shop-surface shadow-lg sm:right-8 sm:left-auto sm:w-96"
            >
                <div class="flex shrink-0 items-center justify-between gap-3 border-b border-shop-line px-4 py-2">
                    <h2 :id="id + '-title'" ref="heading" tabindex="-1" class="text-base font-semibold outline-none">
                        Your cart
                    </h2>
                    <button
                        type="button"
                        class="min-h-11 rounded-md px-2 text-sm font-semibold text-shop-muted hover:bg-shop-tint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                        aria-label="Close cart"
                        @click="closeCart(true)"
                    >
                        Close
                    </button>
                </div>
                <div class="min-h-0 overflow-y-auto overscroll-contain px-4" :aria-busy="loading">
                    <p v-if="notice" role="status" class="mt-3 rounded-md bg-shop-tint p-2 text-sm">{{ notice }}</p>
                    <p v-if="loading && !cart" role="status" class="py-4 text-sm text-shop-muted">Loading cart…</p>
                    <div v-else-if="failed" class="grid justify-items-start py-4 text-sm">
                        <p role="alert" class="text-shop-error">Could not load your cart.</p>
                        <button
                            type="button"
                            class="min-h-11 font-semibold text-shop-accent underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-shop-accent"
                            @click="refreshCart()"
                        >
                            Try again
                        </button>
                    </div>
                    <ul v-else-if="cart?.items.length" class="divide-y divide-shop-line">
                        <CartLineEditor
                            v-for="item in cart.items"
                            :key="item.item_key"
                            :item="item"
                            :currency="cart.currency"
                            :busy="busy || loading"
                            :set-busy="(value) => (busy = value)"
                            @changed="cartChanged"
                        />
                    </ul>
                    <div v-else-if="cart" class="py-4 text-sm">
                        <p class="text-shop-muted">Your cart is empty.</p>
                        <Link
                            href="/products"
                            class="inline-flex min-h-11 items-center font-semibold text-shop-accent underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-shop-accent"
                            @click="closeCart()"
                        >
                            Browse products
                        </Link>
                    </div>
                </div>
                <div v-if="!failed && cart?.items.length" class="shrink-0 border-t border-shop-line px-4 py-3">
                    <div class="mb-2 flex flex-wrap justify-between gap-2 text-sm font-semibold tabular-nums">
                        <span>Total</span>
                        <span>{{ formatMoney(cart.totalCents, cart.currency) }}</span>
                    </div>
                    <button
                        type="button"
                        :disabled="busy || loading"
                        class="min-h-11 w-full rounded-lg bg-shop-accent px-4 text-sm font-semibold text-white hover:bg-shop-accent-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent disabled:opacity-60"
                        @click="openCheckout"
                    >
                        Continue to checkout
                    </button>
                </div>
            </section>
        </Transition>
        <CheckoutModal v-model:open="checkoutOpen" @back-to-cart="showCart" />
    </div>
</template>
