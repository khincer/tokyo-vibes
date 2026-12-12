<script setup lang="ts">
import AdminProducts from '../../features/admin/AdminProducts.vue';
import type { AdminProductsProps } from '../../features/admin/admin.types';

defineOptions({ inheritAttrs: false });

const props = defineProps<AdminProductsProps>();
</script>

<template>
    <AdminProducts v-bind="props" />
</template>
