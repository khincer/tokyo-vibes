<script setup lang="ts">
import AdminDashboard from '../../features/admin/AdminDashboard.vue';
import type { OrderStatus, OrderSummary } from '../../features/admin/admin.types';

defineOptions({ inheritAttrs: false });

const props = defineProps<{ counts: Record<OrderStatus, number>; orders: OrderSummary[] }>();
</script>

<template>
    <AdminDashboard v-bind="props" />
</template>
