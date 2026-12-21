<script setup lang="ts">
import AdminOrders from '../../features/admin/AdminOrders.vue';
import type { AdminOrdersProps } from '../../features/admin/admin.types';

defineOptions({ inheritAttrs: false });

const props = defineProps<AdminOrdersProps>();
</script>

<template>
    <AdminOrders v-bind="props" />
</template>
