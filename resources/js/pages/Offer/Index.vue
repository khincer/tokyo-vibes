<script setup lang="ts">
import OfferScreen from '../../features/offer/OfferScreen.vue';
import type { OfferPageProps } from '../../features/offer/offer.types';

defineOptions({ inheritAttrs: false });

const props = defineProps<OfferPageProps>();
</script>

<template>
    <OfferScreen v-bind="props" />
</template>
