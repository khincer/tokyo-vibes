<script setup lang="ts">
import ConfirmationScreen from '../../features/orders/ConfirmationScreen.vue';
import type { ConfirmationProps } from '../../features/orders/order.types';

defineOptions({ inheritAttrs: false });

const props = defineProps<ConfirmationProps>();
</script>

<template>
    <ConfirmationScreen v-bind="props" />
</template>
