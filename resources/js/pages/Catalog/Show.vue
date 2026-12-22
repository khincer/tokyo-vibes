<script setup lang="ts">
import ProductDetails from '../../features/catalog/ProductDetails.vue';
import type { CatalogProduct, ProductSuggestions } from '../../features/catalog/catalog.types';

defineOptions({ inheritAttrs: false });

const props = defineProps<{
    product: CatalogProduct;
    suggestions: ProductSuggestions[];
    currency: string;
    status?: string | null;
}>();
</script>

<template>
    <ProductDetails :key="product.id" v-bind="props" />
</template>
