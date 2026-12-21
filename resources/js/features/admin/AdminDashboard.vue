<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { computed } from 'vue';
import AdminOrderBoard from './AdminOrderBoard.vue';
import AdminShell from './AdminShell.vue';
import type { OrderBoard, OrderStatus, OrderSummary } from './admin.types';
import { panelClass, primaryButton, secondaryButton, textLink } from './admin.ui';

const props = defineProps<{
    hasProducts: boolean;
    counts: Record<OrderStatus, number>;
    board: OrderBoard;
    closed: OrderSummary[];
}>();

const open = computed(() => props.counts.pending + props.counts.confirmed + props.counts.dispatched);
const hasOrders = computed(() => Object.values(props.counts).some((count) => count > 0));
</script>

<template>
    <Head title="Dashboard" />
    <AdminShell current="dashboard">
        <div class="flex flex-wrap items-center justify-between gap-4">
            <h1 class="text-3xl font-semibold tracking-tight sm:text-4xl">
                {{ open }} open {{ open === 1 ? 'order' : 'orders' }}
            </h1>
            <Link v-if="hasProducts" href="/admin/products?create=1" :class="secondaryButton">Add product</Link>
        </div>
        <section
            v-if="!hasProducts"
            :class="[panelClass, 'mt-6 flex flex-wrap items-center gap-4 p-5']"
            aria-label="Set up your shop"
        >
            <Link href="/admin/products?create=1" :class="primaryButton">Add your first product</Link>
            <Link href="/" :class="textLink">View storefront</Link>
        </section>
        <AdminOrderBoard v-if="hasProducts || hasOrders" :counts="counts" :board="board" :closed="closed" />
    </AdminShell>
</template>
