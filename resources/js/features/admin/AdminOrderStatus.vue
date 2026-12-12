<script setup lang="ts">
import { orderStatusLabels, type OrderStatus } from './admin.types';

defineProps<{ status: OrderStatus }>();
</script>

<template>
    <span
        class="inline-flex rounded-full px-2.5 py-1 text-xs font-semibold"
        :class="
            status === 'cancelled'
                ? 'bg-shop-error-bg text-shop-error'
                : status === 'pending'
                  ? 'bg-shop-canvas text-shop-ink'
                  : 'bg-shop-tint text-shop-accent'
        "
    >
        {{ orderStatusLabels[status] }}
    </span>
</template>
