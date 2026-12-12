<script setup lang="ts">
import AdminCollections from '../../features/admin/AdminCollections.vue';
import type { AdminCollection } from '../../features/admin/admin.types';

defineOptions({ inheritAttrs: false });
const props = defineProps<{ collections: AdminCollection[] }>();
</script>

<template>
    <AdminCollections v-bind="props" />
</template>
