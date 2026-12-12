<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import AdminOrderList from './AdminOrderList.vue';
import AdminShell from './AdminShell.vue';
import type { OrderSummary } from './admin.types';

defineProps<{ orders: OrderSummary[] }>();
</script>

<template>
    <Head title="Orders" />
    <AdminShell current="orders">
        <h1 class="text-3xl font-semibold tracking-tight sm:text-4xl">Orders</h1>
        <p class="mt-2 mb-5 text-shop-muted">Up to 100 orders, newest first.</p>
        <AdminOrderList :orders="orders" />
    </AdminShell>
</template>
