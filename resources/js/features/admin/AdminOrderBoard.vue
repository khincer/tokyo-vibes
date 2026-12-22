<script setup lang="ts">
import { shortReference } from '../../lib/short-reference';
import { Link, router } from '@inertiajs/vue3';
import { nextTick, ref } from 'vue';
import { formatMoney } from '../../lib/format-money';
import AdminOrderStatus from './AdminOrderStatus.vue';
import type { OpenOrderStatus, OrderBoard, OrderStatus, OrderSummary } from './admin.types';
import { formatOrderDate, isoOrderDate, panelClass, primaryButton, secondaryButton, textLink } from './admin.ui';

defineProps<{ counts: Record<OrderStatus, number>; board: OrderBoard; closed: OrderSummary[] }>();

const columns = [
    { status: 'pending', title: 'To confirm', next: 'confirmed', action: 'Confirm order', done: 'confirmed' },
    {
        status: 'confirmed',
        title: 'To dispatch',
        next: 'dispatched',
        action: 'Mark as dispatched',
        done: 'marked as dispatched',
    },
    {
        status: 'dispatched',
        title: 'On the way',
        next: 'completed',
        action: 'Mark as completed',
        done: 'marked as completed',
    },
] as const satisfies readonly { status: OpenOrderStatus; [key: string]: string }[];

const busy = ref(false);
const notice = ref('');
const failure = ref('');
const failureMessage = ref<HTMLElement>();
const cardLink =
    'block rounded-lg underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent';

function advance(order: OrderSummary, column: (typeof columns)[number]) {
    if (busy.value) return;
    busy.value = true;
    notice.value = '';
    failure.value = '';
    router.patch(
        '/admin/orders/' + order.id + '/status',
        { status: column.next, from: 'board' },
        {
            preserveScroll: true,
            onSuccess: async () => {
                notice.value = 'Order ' + shortReference(order.order_number) + ' ' + column.done + '.';
                await nextTick();
                document.getElementById('order-link-' + order.id)?.focus();
            },
            onHttpException: (response) => {
                void fail(
                    response.status === 409
                        ? 'Order ' +
                              shortReference(order.order_number) +
                              ' changed elsewhere, so the board was reloaded.'
                        : 'Order ' +
                              shortReference(order.order_number) +
                              ' could not be updated. The board was reloaded.',
                );
                router.reload();
                return false;
            },
            onError: () => void fail('Order ' + shortReference(order.order_number) + ' could not be updated.'),
            onNetworkError: () => {
                void fail('Could not reach the shop. Check your connection and try again.');
                return false;
            },
            onFinish: () => {
                busy.value = false;
            },
        },
    );
}

async function fail(message: string) {
    failure.value = message;
    await nextTick();
    failureMessage.value?.focus();
}
</script>

<template>
    <p role="status" class="mt-3 min-h-6 font-semibold text-shop-accent">{{ notice }}</p>
    <p
        v-if="failure"
        ref="failureMessage"
        role="alert"
        tabindex="-1"
        class="mb-3 rounded-lg border border-shop-error bg-shop-error-bg px-4 py-3 text-shop-error"
    >
        {{ failure }}
    </p>

    <div class="grid items-start gap-4 lg:grid-cols-3">
        <section
            v-for="column in columns"
            :key="column.status"
            :aria-labelledby="'column-' + column.status"
            class="min-w-0 rounded-2xl bg-shop-line/40 p-3"
        >
            <div class="mb-3 flex items-center justify-between gap-2 px-1">
                <h2 :id="'column-' + column.status" class="font-semibold">{{ column.title }}</h2>
                <span class="text-sm font-semibold text-shop-muted tabular-nums">{{ counts[column.status] }}</span>
            </div>
            <p v-if="!board[column.status].length" class="px-1 pb-2 text-sm text-shop-muted">Nothing waiting.</p>
            <ul v-else class="grid gap-3">
                <li v-for="order in board[column.status]" :key="order.id" :class="[panelClass, 'grid gap-3 p-4']">
                    <Link :id="'order-link-' + order.id" :href="'/admin/orders/' + order.id" :class="cardLink">
                        <span class="flex items-start justify-between gap-3 font-semibold">
                            <span class="min-w-0 wrap-anywhere">{{ order.customer_name }}</span>
                            <span class="shrink-0 tabular-nums">{{
                                formatMoney(order.total_cents, order.currency)
                            }}</span>
                        </span>
                        <span class="block text-sm break-all text-shop-muted">{{
                            shortReference(order.order_number)
                        }}</span>
                        <time :datetime="isoOrderDate(order.created_at)" class="block text-sm text-shop-muted">{{
                            formatOrderDate(order.created_at)
                        }}</time>
                    </Link>
                    <button
                        type="button"
                        :class="column.status === 'pending' ? primaryButton : secondaryButton"
                        :aria-label="column.action + ': ' + shortReference(order.order_number)"
                        :disabled="busy"
                        @click="advance(order, column)"
                    >
                        {{ column.action }}
                    </button>
                </li>
            </ul>
            <Link
                v-if="counts[column.status] > board[column.status].length"
                :href="'/admin/orders?status=' + column.status"
                :class="[textLink, 'mt-2 px-1']"
            >
                {{ counts[column.status] - board[column.status].length }} more in Orders
            </Link>
        </section>
    </div>

    <section class="mt-8" aria-labelledby="recently-closed">
        <div class="mb-2 flex flex-wrap items-center justify-between gap-x-4">
            <h2 id="recently-closed" class="text-xl font-semibold">Recently closed</h2>
            <Link href="/admin/orders" :class="textLink">View all orders</Link>
        </div>
        <div :class="panelClass">
            <p v-if="!closed.length" class="px-4 py-5 text-shop-muted sm:px-6">No closed orders yet.</p>
            <ul v-else class="divide-y divide-shop-line">
                <li
                    v-for="order in closed"
                    :key="order.id"
                    class="flex flex-wrap items-center justify-between gap-x-4 gap-y-1 px-4 py-3 sm:px-6"
                >
                    <Link
                        :id="'order-link-' + order.id"
                        :href="'/admin/orders/' + order.id"
                        :class="[cardLink, 'min-w-0 flex-1 basis-48 py-1']"
                    >
                        <span class="font-semibold wrap-anywhere">{{ order.customer_name }}</span>
                        <span class="block text-sm break-all text-shop-muted">{{
                            shortReference(order.order_number)
                        }}</span>
                    </Link>
                    <span class="ml-auto flex items-center gap-4">
                        <AdminOrderStatus :status="order.status" />
                        <span class="min-w-20 text-right font-semibold tabular-nums">{{
                            formatMoney(order.total_cents, order.currency)
                        }}</span>
                    </span>
                </li>
            </ul>
        </div>
    </section>
</template>
