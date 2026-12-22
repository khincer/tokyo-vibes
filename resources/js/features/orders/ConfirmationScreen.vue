<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import { shortReference } from '../../lib/short-reference';
import StorefrontLayout from '../../layouts/StorefrontLayout.vue';
import OrderSummary from './OrderSummary.vue';
import type { ConfirmationProps } from './order.types';

const props = defineProps<ConfirmationProps>();

const statusLabels = {
    pending: 'Awaiting confirmation',
    confirmed: 'Confirmed',
    dispatched: 'Dispatched',
    completed: 'Completed',
    cancelled: 'Cancelled',
};

const headings = {
    pending: 'Thanks, your order is in',
    confirmed: 'Your order is confirmed',
    dispatched: 'Your order is on its way',
    completed: 'Your order is complete',
    cancelled: 'Your order was cancelled',
};
const steps = ['Placed', 'Confirmed', 'Dispatched', 'Completed'];
const reached = computed(() => ['pending', 'confirmed', 'dispatched', 'completed'].indexOf(props.order.status));

const checking = ref(false);
const copied = ref(false);
const link = ref('');

async function copyLink() {
    try {
        await navigator.clipboard.writeText(window.location.href);
        copied.value = true;
    } catch {
        // No clipboard outside a secure context: show the link so it can be copied by hand.
        link.value = window.location.href;
    }
}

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
    <Head title="Order status">
        <meta name="referrer" content="no-referrer" />
    </Head>
    <StorefrontLayout>
        <div class="mx-auto max-w-5xl">
            <h1 class="mb-1 text-3xl leading-tight font-semibold tracking-tight sm:text-4xl">
                {{ headings[order.status] }}
            </h1>
            <p class="mb-5 text-shop-muted">
                Order
                <strong class="font-semibold wrap-break-word text-shop-ink">{{
                    shortReference(order.order_number)
                }}</strong>
                · {{ order.placed_on }}
            </p>
            <div class="grid items-start gap-4 lg:grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)]">
                <section
                    aria-labelledby="order-state"
                    class="grid gap-3 rounded-2xl border border-shop-line bg-shop-surface p-5 sm:p-6"
                >
                    <ol v-if="reached >= 0" aria-label="Order progress" class="grid grid-cols-4 gap-1.5">
                        <li
                            v-for="(label, index) in steps"
                            :key="label"
                            :aria-current="index === reached ? 'step' : undefined"
                            class="border-t-3 pt-1.5 text-xs font-semibold"
                            :class="
                                index <= reached
                                    ? 'border-shop-accent text-shop-accent'
                                    : 'border-shop-line text-shop-muted'
                            "
                        >
                            {{ label }}
                        </li>
                    </ol>
                    <div role="status">
                        <h2 id="order-state" class="text-lg font-semibold tracking-tight">
                            {{ statusLabels[order.status] }}
                        </h2>
                        <p class="mt-1 text-shop-muted">
                            <template v-if="order.status === 'pending'">
                                We’ll contact you on
                                <strong class="font-semibold text-shop-ink">{{ order.phone_hint }} ••••</strong> to
                                confirm. Your receipt appears here after that.
                            </template>
                            <template v-else-if="order.status === 'cancelled'">
                                This order was cancelled. Its receipt is no longer available.
                            </template>
                            <template v-else>Download your order receipt with its verification QR code.</template>
                        </p>
                    </div>
                    <a
                        v-if="whatsAppUrl"
                        :href="whatsAppUrl"
                        target="_blank"
                        rel="noreferrer"
                        class="inline-flex min-h-11 items-center justify-center rounded-lg bg-shop-accent px-4 font-semibold text-white hover:bg-shop-accent-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                    >
                        Message us on WhatsApp <span class="sr-only">(opens in a new tab)</span>
                    </a>
                    <a
                        v-if="receiptUrl"
                        :href="receiptUrl"
                        download
                        class="inline-flex min-h-11 items-center justify-center rounded-lg bg-shop-accent px-4 font-semibold text-white hover:bg-shop-accent-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                        >Download receipt</a
                    >
                    <button
                        type="button"
                        class="min-h-11 cursor-pointer rounded-lg border border-shop-control px-4 text-sm font-semibold text-shop-ink hover:bg-shop-tint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent disabled:opacity-60"
                        @click="copyLink"
                    >
                        {{ copied ? 'Link copied' : 'Copy order link' }}
                    </button>
                    <input
                        v-if="link"
                        :value="link"
                        readonly
                        aria-label="Order link"
                        class="min-h-11 w-full rounded-lg border border-shop-control bg-shop-surface px-3 text-sm"
                        @focus="($event.target as HTMLInputElement).select()"
                    />
                    <button
                        v-if="reached >= 0 && order.status !== 'completed'"
                        type="button"
                        :disabled="checking"
                        class="min-h-11 cursor-pointer rounded-lg border border-shop-control px-4 text-sm font-semibold text-shop-ink hover:bg-shop-tint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent disabled:opacity-60"
                        @click="checkStatus"
                    >
                        {{ checking ? 'Checking…' : 'Check status' }}
                    </button>
                    <p class="text-sm text-shop-muted">
                        Save the link to check your order from any device. Anyone with it can see this order.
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
