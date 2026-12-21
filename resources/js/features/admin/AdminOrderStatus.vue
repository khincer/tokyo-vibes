<script setup lang="ts">
import { orderStatusLabels, type OrderStatus } from './admin.types';

defineProps<{ status: OrderStatus }>();

const colors: Record<OrderStatus, string> = {
    pending: 'bg-amber-100 text-amber-900',
    confirmed: 'bg-blue-100 text-blue-800',
    dispatched: 'bg-violet-100 text-violet-800',
    completed: 'bg-green-100 text-green-800',
    cancelled: 'bg-slate-100 text-slate-600',
};
</script>

<template>
    <span class="inline-flex rounded-full px-2.5 py-1 text-xs font-semibold" :class="colors[status]">
        {{ orderStatusLabels[status] }}
    </span>
</template>
