<script setup lang="ts">
import { shortReference } from '../../lib/short-reference';
import { Head, Link, useForm } from '@inertiajs/vue3';
import { computed } from 'vue';
import { formatMoney } from '../../lib/format-money';
import AdminOrderStatus from './AdminOrderStatus.vue';
import AdminShell from './AdminShell.vue';
import type { OrderDetail, OrderItem, OrderStatus } from './admin.types';
import {
    dangerButton,
    formatOrderDate,
    isoOrderDate,
    panelClass,
    primaryButton,
    secondaryButton,
    textLink,
} from './admin.ui';

const props = defineProps<{ order: OrderDetail; items: OrderItem[]; receiptUrl: string | null }>();
const transitions = {
    pending: { status: 'confirmed', text: 'Confirm order' },
    confirmed: { status: 'dispatched', text: 'Mark as dispatched' },
    dispatched: { status: 'completed', text: 'Mark as completed' },
} as const;

const next = computed(() => transitions[props.order.status as keyof typeof transitions]);
const canCancel = computed(() => props.order.status === 'pending' || props.order.status === 'confirmed');
const change = useForm<{ status: Exclude<OrderStatus, 'pending'> }>({ status: 'confirmed' });

function updateStatus(status: Exclude<OrderStatus, 'pending'>) {
    if (change.processing) return;
    if (status === 'cancelled') {
        const message = props.receiptUrl
            ? 'Cancel this order? Its receipt will no longer verify.'
            : 'Cancel this order? This cannot be undone.';
        if (!window.confirm(message)) return;
    }
    change.status = status;
    change.patch('/admin/orders/' + props.order.id + '/status', { preserveScroll: true });
}
</script>

<template>
    <Head :title="'Order ' + shortReference(order.order_number)" />
    <AdminShell current="order">
        <Link href="/admin/orders" :class="[textLink, 'mb-2']">Back to orders</Link>
        <div class="mb-5 flex flex-wrap items-center gap-x-3 gap-y-2">
            <h1 class="text-3xl font-semibold tracking-tight break-all sm:text-4xl">
                Order {{ shortReference(order.order_number) }}
            </h1>
            <AdminOrderStatus :status="order.status" />
        </div>
        <div class="grid items-start gap-4 lg:grid-cols-[minmax(0,1.4fr)_minmax(0,1fr)]">
            <section :class="[panelClass, 'min-w-0 p-4 sm:p-6']" aria-labelledby="order-items">
                <h2 id="order-items" class="mb-2 text-xl font-semibold">Items</h2>
                <ul class="divide-y divide-shop-line">
                    <li
                        v-for="(item, index) in items"
                        :key="index"
                        class="grid grid-cols-[minmax(0,1fr)_auto] gap-x-3 border-shop-line py-3"
                    >
                        <div class="min-w-0">
                            <p class="font-semibold wrap-break-word">{{ item.product_name }}</p>
                            <p v-if="item.variant_name" class="text-sm wrap-break-word text-shop-muted">
                                {{ item.variant_name }}
                            </p>
                            <p class="text-sm text-shop-muted tabular-nums">
                                {{ item.quantity }} × {{ formatMoney(item.unit_price_cents, order.currency) }}
                            </p>
                        </div>
                        <p class="font-semibold tabular-nums">
                            {{ formatMoney(item.line_total_cents, order.currency) }}
                        </p>
                    </li>
                </ul>
                <dl class="mt-2 flex flex-wrap justify-between gap-x-4 border-t border-shop-line pt-4">
                    <dt class="font-semibold">Total</dt>
                    <dd class="text-lg font-semibold tabular-nums">
                        {{ formatMoney(order.total_cents, order.currency) }}
                    </dd>
                </dl>
            </section>
            <div class="min-w-0 space-y-4">
                <section :class="[panelClass, 'p-4 sm:p-6']" aria-labelledby="delivery-details">
                    <h2 id="delivery-details" class="text-xl font-semibold">Delivery details</h2>
                    <dl class="mt-4 grid gap-3 wrap-break-word">
                        <div>
                            <dt class="text-sm font-semibold text-shop-muted">Customer</dt>
                            <dd>{{ order.customer_name }}</dd>
                        </div>
                        <div>
                            <dt class="text-sm font-semibold text-shop-muted">Phone</dt>
                            <dd>{{ order.customer_phone }}</dd>
                        </div>
                        <div>
                            <dt class="text-sm font-semibold text-shop-muted">Address</dt>
                            <dd class="whitespace-pre-wrap">{{ order.delivery_address }}</dd>
                        </div>
                        <div v-if="order.notes">
                            <dt class="text-sm font-semibold text-shop-muted">Notes</dt>
                            <dd class="whitespace-pre-wrap">{{ order.notes }}</dd>
                        </div>
                        <div>
                            <dt class="text-sm font-semibold text-shop-muted">Placed</dt>
                            <dd>
                                <time :datetime="isoOrderDate(order.created_at)">{{
                                    formatOrderDate(order.created_at)
                                }}</time>
                            </dd>
                        </div>
                    </dl>
                </section>
                <section
                    v-if="next || canCancel || receiptUrl"
                    :class="[panelClass, 'p-4 sm:p-6']"
                    aria-labelledby="order-actions"
                >
                    <h2 id="order-actions" class="text-xl font-semibold">Order actions</h2>
                    <div class="mt-3 flex flex-wrap gap-2">
                        <button
                            v-if="next"
                            type="button"
                            :class="primaryButton"
                            :disabled="change.processing"
                            @click="updateStatus(next.status)"
                        >
                            {{ change.processing && change.status === next.status ? 'Saving…' : next.text }}
                        </button>
                        <a v-if="receiptUrl" :href="receiptUrl" :class="secondaryButton">Download receipt</a>
                        <button
                            v-if="canCancel"
                            type="button"
                            :class="dangerButton"
                            :disabled="change.processing"
                            @click="updateStatus('cancelled')"
                        >
                            {{ change.processing && change.status === 'cancelled' ? 'Cancelling…' : 'Cancel order' }}
                        </button>
                    </div>
                    <p v-if="change.errors.status" role="alert" class="mt-3 text-sm text-shop-error">
                        {{ change.errors.status }}
                    </p>
                </section>
            </div>
        </div>
    </AdminShell>
</template>
