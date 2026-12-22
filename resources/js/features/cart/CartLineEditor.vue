<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, watch } from 'vue';
import { formatMoney } from '../../lib/format-money';
import { overlayHeaders } from './cart-overlay';
import type { CartItem } from './cart.types';
import QuantityStepper from './QuantityStepper.vue';

const props = defineProps<{ item: CartItem; currency: string; busy: boolean; setBusy: (busy: boolean) => void }>();
const emit = defineEmits<{ changed: [status?: string] }>();

const quantity = useForm({ quantity: props.item.quantity });
const removal = useForm({});
const endpoint = computed(() => `/cart/items/${encodeURIComponent(props.item.item_key)}`);
const quantityId = computed(() => `quantity-${props.item.item_key}`);
const errorId = computed(() => `quantity-error-${props.item.item_key}`);

// A newer local edit survives the refreshed server value and is sent next.
watch(
    () => props.item.quantity,
    (value, previous) => {
        quantity.defaults('quantity', value);
        if (quantity.quantity === previous) quantity.quantity = value;
    },
);

let timer: number | undefined;

function scheduleUpdate(delay = 500) {
    window.clearTimeout(timer);
    timer = window.setTimeout(updateQuantity, delay);
}

watch(
    () => quantity.quantity,
    () => scheduleUpdate(),
);
onBeforeUnmount(() => {
    if (timer !== undefined) updateQuantity();
});

function updateQuantity() {
    window.clearTimeout(timer);
    timer = undefined;
    const value = quantity.quantity;
    if (value === props.item.quantity || !Number.isInteger(value) || value < 1 || value > 99) return;
    if (props.busy) {
        scheduleUpdate();
        return;
    }
    quantity.patch(endpoint.value, {
        headers: overlayHeaders,
        preserveScroll: true,
        onStart: () => props.setBusy(true),
        onSuccess: (page) => {
            const status = typeof page.props.status === 'string' ? page.props.status : undefined;
            if (status) quantity.quantity = props.item.quantity;
            emit('changed', status);
        },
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
        <div class="flex items-start gap-3">
            <img
                v-if="item.image_url"
                :src="item.image_url"
                alt=""
                width="56"
                height="56"
                class="size-14 shrink-0 rounded-lg border border-shop-line bg-shop-tint object-cover"
            />
            <div v-else aria-hidden="true" class="size-14 shrink-0 rounded-lg border border-shop-line bg-shop-tint" />
            <div class="min-w-0 flex-1">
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
                <QuantityStepper
                    :id="quantityId"
                    v-model="quantity.quantity"
                    :disabled="removal.processing"
                    :invalid="Boolean(quantity.errors.quantity)"
                    :describedby="quantity.errors.quantity ? errorId : undefined"
                />
            </div>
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
        <p role="status" class="sr-only">{{ quantity.processing ? 'Saving quantity…' : '' }}</p>
        <p v-if="quantity.errors.quantity" :id="errorId" role="alert" class="text-sm text-shop-error">
            {{ quantity.errors.quantity }}
        </p>
    </li>
</template>
