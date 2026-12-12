<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { ref } from 'vue';
import StorefrontLayout from '../../layouts/StorefrontLayout.vue';
import OrderSummary from './OrderSummary.vue';
import type { ConfirmationProps } from './order.types';

defineProps<ConfirmationProps>();

const statusLabels = {
    pending: 'Awaiting confirmation',
    confirmed: 'Confirmed',
    dispatched: 'Dispatched',
    completed: 'Completed',
    cancelled: 'Cancelled',
};

const checking = ref(false);

function checkStatus() {
    if (checking.value) return;
    router.reload({
        onStart: () => {
            checking.value = true;
        },
        onFinish: () => {
            checking.value = false;
        },
    });
}
</script>

<template>
    <Head title="Order status" />
    <StorefrontLayout>
        <div class="mx-auto max-w-5xl">
            <h1 class="mb-2 text-4xl leading-tight font-semibold tracking-tight sm:text-5xl">Order status</h1>
            <p class="mb-5 text-shop-muted sm:mb-7">
                Order reference:
                <strong class="font-semibold wrap-break-word text-shop-ink">{{ order.order_number }}</strong>
            </p>
            <div class="grid items-start gap-5 lg:grid-cols-2 lg:gap-8">
                <section
                    aria-labelledby="order-state"
                    class="rounded-2xl border border-shop-line bg-shop-surface p-5 sm:p-6"
                >
                    <div role="status">
                        <h2 id="order-state" class="text-xl font-semibold tracking-tight">
                            {{ statusLabels[order.status] }}
                        </h2>
                        <p class="mt-2 text-shop-muted">
                            <template v-if="order.status === 'pending'">
                                Your order was saved. The store still needs to confirm it before your receipt is
                                available.
                            </template>
                            <template v-else-if="order.status === 'cancelled'">
                                This order was cancelled. Its receipt is no longer available.
                            </template>
                            <template v-else>Download your order receipt with its verification QR code.</template>
                        </p>
                    </div>
                    <div class="mt-5 flex flex-wrap gap-3">
                        <a
                            v-if="whatsAppUrl"
                            :href="whatsAppUrl"
                            target="_blank"
                            rel="noreferrer"
                            class="inline-flex min-h-11 items-center rounded-lg bg-shop-accent px-4 font-semibold text-white hover:bg-shop-accent-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                        >
                            Open WhatsApp <span class="sr-only">(opens in a new tab)</span>
                        </a>
                        <a
                            v-if="receiptUrl"
                            :href="receiptUrl"
                            download
                            class="inline-flex min-h-11 items-center rounded-lg bg-shop-accent px-4 font-semibold text-white hover:bg-shop-accent-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                        >
                            Download receipt
                        </a>
                        <button
                            v-if="
                                order.status === 'pending' ||
                                order.status === 'confirmed' ||
                                order.status === 'dispatched'
                            "
                            type="button"
                            :disabled="checking"
                            class="min-h-11 rounded-lg border border-shop-control px-4 text-sm font-semibold text-shop-accent hover:bg-shop-tint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent disabled:opacity-60"
                            @click="checkStatus"
                        >
                            {{ checking ? 'Checking…' : 'Check status' }}
                        </button>
                    </div>
                    <p class="mt-4 text-sm text-shop-muted">
                        Reopen this page in the same browser to check this order.
                    </p>
                </section>
                <OrderSummary :items="items" :total-cents="order.total_cents" :currency="order.currency" />
            </div>
            <Link
                href="/products"
                class="mt-4 inline-flex min-h-11 items-center rounded-lg px-3 text-sm font-semibold text-shop-accent hover:bg-shop-tint hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
            >
                Continue shopping
            </Link>
        </div>
    </StorefrontLayout>
</template>
