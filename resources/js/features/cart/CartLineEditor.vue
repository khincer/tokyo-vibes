<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed, watch } from 'vue';
import { formatMoney } from '../../lib/format-money';
import { overlayHeaders } from './cart-overlay';
import type { CartItem } from './cart.types';

const props = defineProps<{ item: CartItem; currency: string; busy: boolean; setBusy: (busy: boolean) => void }>();
const emit = defineEmits<{ changed: [status?: string] }>();

const quantity = useForm({ quantity: props.item.quantity });
const removal = useForm({});
const endpoint = computed(() => `/cart/items/${encodeURIComponent(props.item.item_key)}`);
const quantityId = computed(() => `quantity-${props.item.item_key}`);
const errorId = computed(() => `quantity-error-${props.item.item_key}`);

watch(
    () => props.item.quantity,
    (value) => {
        quantity.defaults('quantity', value);
        quantity.reset();
    },
);

function updateQuantity() {
    if (props.busy || quantity.quantity === props.item.quantity) return;
    quantity.patch(endpoint.value, {
        headers: overlayHeaders,
        preserveScroll: true,
        onStart: () => props.setBusy(true),
        onSuccess: (page) => emit('changed', typeof page.props.status === 'string' ? page.props.status : undefined),
        onFinish: () => props.setBusy(false),
    });
}

function removeItem() {
    if (props.busy) return;
    removal.delete(endpoint.value, {
        headers: overlayHeaders,
        preserveScroll: true,
        onStart: () => props.setBusy(true),
        onSuccess: (page) => emit('changed', typeof page.props.status === 'string' ? page.props.status : undefined),
        onFinish: () => props.setBusy(false),
    });
}
</script>

<template>
    <li class="grid gap-2 py-3">
        <div class="flex flex-wrap items-start justify-between gap-x-5 gap-y-1">
            <div class="min-w-0">
                <h3 class="font-semibold wrap-break-word">{{ item.product_name }}</h3>
                <p v-if="item.variant_name" class="mt-0.5 text-sm wrap-break-word text-shop-muted">
                    {{ item.variant_name }}
                </p>
                <p class="mt-1 text-sm text-shop-muted tabular-nums">
                    {{ formatMoney(item.unit_price_cents, currency) }} each
                </p>
            </div>
            <p class="font-semibold text-shop-accent tabular-nums">
                {{ formatMoney(item.line_total_cents, currency) }}
            </p>
        </div>
        <form class="flex flex-wrap items-end gap-x-3 gap-y-2" @submit.prevent="updateQuantity">
            <div class="grid gap-1">
                <label :for="quantityId" class="text-sm font-semibold">
                    Quantity
                    <span class="sr-only">for {{ item.product_name }} {{ item.variant_name }}</span>
                </label>
                <input
                    :id="quantityId"
                    v-model.number="quantity.quantity"
                    type="number"
                    name="quantity"
                    inputmode="numeric"
                    min="1"
                    max="99"
                    step="1"
                    required
                    :disabled="busy"
                    :aria-invalid="quantity.errors.quantity ? 'true' : undefined"
                    :aria-describedby="quantity.errors.quantity ? errorId : undefined"
                    class="min-h-11 w-20 rounded-lg border border-shop-control bg-shop-surface px-2 text-shop-ink tabular-nums focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                />
            </div>
            <button
                type="submit"
                :disabled="busy || quantity.quantity === item.quantity"
                class="min-h-11 rounded-lg border border-shop-control px-3 text-sm font-semibold text-shop-accent hover:bg-shop-tint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent disabled:opacity-60"
            >
                {{ quantity.processing ? 'Updating…' : 'Update' }}
                <span class="sr-only"> quantity for {{ item.product_name }} {{ item.variant_name }}</span>
            </button>
            <button
                type="button"
                :disabled="busy"
                class="min-h-11 rounded-lg px-3 text-sm font-semibold text-shop-error hover:bg-shop-error-bg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent disabled:opacity-60"
                @click="removeItem"
            >
                {{ removal.processing ? 'Removing…' : 'Remove' }}
                <span class="sr-only"> {{ item.product_name }} {{ item.variant_name }}</span>
            </button>
        </form>
        <p v-if="quantity.errors.quantity" :id="errorId" role="alert" class="text-sm text-shop-error">
            {{ quantity.errors.quantity }}
        </p>
    </li>
</template>
