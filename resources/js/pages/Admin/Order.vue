<script setup lang="ts">
import AdminOrder from '../../features/admin/AdminOrder.vue';
import type { OrderDetail, OrderItem } from '../../features/admin/admin.types';

defineOptions({ inheritAttrs: false });

const props = defineProps<{ order: OrderDetail; items: OrderItem[]; receiptUrl: string | null }>();
</script>

<template>
    <AdminOrder v-bind="props" />
</template>
