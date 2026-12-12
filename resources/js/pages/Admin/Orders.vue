<script setup lang="ts">
import AdminOrders from '../../features/admin/AdminOrders.vue';
import type { OrderSummary } from '../../features/admin/admin.types';

defineOptions({ inheritAttrs: false });

const props = defineProps<{ orders: OrderSummary[] }>();
</script>

<template>
    <AdminOrders v-bind="props" />
</template>
