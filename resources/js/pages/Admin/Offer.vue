<script setup lang="ts">
import AdminOffer from '../../features/admin/AdminOffer.vue';
import type { AdminSlide, AdminSlideTarget } from '../../features/admin/admin.types';

defineOptions({ inheritAttrs: false });
const props = defineProps<{ slides: AdminSlide[]; products: AdminSlideTarget[]; collections: AdminSlideTarget[] }>();
</script>

<template>
    <AdminOffer v-bind="props" />
</template>
