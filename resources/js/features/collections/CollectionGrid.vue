<script setup lang="ts">
import CollectionCard from './CollectionCard.vue';
import type { CollectionWithImages } from './collection.types';

defineProps<{ collections: CollectionWithImages[]; heading: 'h2' | 'h3' }>();
</script>

<template>
    <ul class="grid gap-2 min-[30rem]:grid-cols-2 md:grid-cols-3">
        <li v-for="collection in collections" :key="collection.id" class="min-w-0">
            <CollectionCard :collection="collection" :heading="heading" />
        </li>
    </ul>
</template>
