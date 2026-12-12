<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { formatMoney } from '../../lib/format-money';
import AdminOrderStatus from './AdminOrderStatus.vue';
import type { OrderSummary } from './admin.types';
import { formatOrderDate, isoOrderDate, panelClass } from './admin.ui';

defineProps<{ orders: OrderSummary[] }>();
</script>

<template>
    <div :class="panelClass">
        <p v-if="orders.length === 0" class="px-5 py-8 text-shop-muted sm:px-7">No orders yet.</p>
        <ul v-else class="divide-y divide-shop-line">
            <li v-for="order in orders" :key="order.id">
                <Link
                    :href="'/admin/orders/' + order.id"
                    class="group grid min-h-11 grid-cols-[minmax(0,1fr)_auto] items-center gap-x-4 gap-y-2 rounded-lg px-4 py-4 hover:bg-shop-tint focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-shop-accent sm:grid-cols-[minmax(0,1fr)_minmax(0,1fr)_8rem_auto] sm:px-6"
                >
                    <p class="min-w-0 font-semibold break-all group-hover:text-shop-accent">{{ order.order_number }}</p>
                    <p class="order-3 min-w-0 wrap-break-word text-shop-muted sm:order-none">
                        {{ order.customer_name }}
                    </p>
                    <time
                        :datetime="isoOrderDate(order.created_at)"
                        class="order-4 text-sm text-shop-muted sm:order-none"
                        >{{ formatOrderDate(order.created_at) }}</time
                    >
                    <span class="grid justify-items-end gap-1.5 text-right">
                        <AdminOrderStatus :status="order.status" />
                        <span class="font-semibold tabular-nums">{{
                            formatMoney(order.total_cents, order.currency)
                        }}</span>
                    </span>
                </Link>
            </li>
        </ul>
    </div>
</template>
