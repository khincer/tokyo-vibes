<script setup lang="ts">
import CatalogScreen from '../../features/catalog/CatalogScreen.vue';
import type { CatalogPageProps } from '../../features/catalog/catalog.types';

defineOptions({ inheritAttrs: false });

const props = defineProps<CatalogPageProps>();
</script>

<template>
    <CatalogScreen v-bind="props" />
</template>
