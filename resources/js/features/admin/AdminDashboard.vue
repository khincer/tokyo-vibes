<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import AdminOrderList from './AdminOrderList.vue';
import AdminShell from './AdminShell.vue';
import { orderStatusLabels, type OrderStatus, type OrderSummary } from './admin.types';
import { panelClass, textLink } from './admin.ui';

defineProps<{ counts: Record<OrderStatus, number>; orders: OrderSummary[] }>();
</script>

<template>
    <Head title="Dashboard" />
    <AdminShell current="dashboard">
        <h1 class="text-3xl font-semibold tracking-tight sm:text-4xl">Dashboard</h1>
        <dl class="mt-6 grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5">
            <div
                v-for="(label, status) in orderStatusLabels"
                :key="status"
                :class="[
                    panelClass,
                    'px-4 py-3 sm:px-5',
                    status === 'pending' ? 'border-shop-control bg-shop-tint' : '',
                ]"
            >
                <dt class="text-sm font-semibold text-shop-muted">{{ label }}</dt>
                <dd class="mt-1 text-2xl font-semibold tabular-nums">{{ counts[status] }}</dd>
            </div>
        </dl>
        <section class="mt-8" aria-labelledby="recent-orders">
            <div class="mb-2 flex flex-wrap items-center justify-between gap-x-4">
                <h2 id="recent-orders" class="text-xl font-semibold">Recent orders</h2>
                <Link href="/admin/orders" :class="textLink">View all orders</Link>
            </div>
            <AdminOrderList :orders="orders" />
        </section>
    </AdminShell>
</template>
