<script setup lang="ts">
import AdminDashboard from '../../features/admin/AdminDashboard.vue';
import type { OrderBoard, OrderStatus, OrderSummary } from '../../features/admin/admin.types';

defineOptions({ inheritAttrs: false });

const props = defineProps<{
    hasProducts: boolean;
    counts: Record<OrderStatus, number>;
    board: OrderBoard;
    closed: OrderSummary[];
}>();
</script>

<template>
    <AdminDashboard v-bind="props" />
</template>
