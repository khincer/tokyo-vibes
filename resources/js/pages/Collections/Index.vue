<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import CollectionGrid from '../../features/collections/CollectionGrid.vue';
import type { CollectionWithImages } from '../../features/collections/collection.types';
import StorefrontLayout from '../../layouts/StorefrontLayout.vue';

defineOptions({ inheritAttrs: false });
defineProps<{ collections: CollectionWithImages[] }>();
</script>

<template>
    <Head title="Collections" />
    <StorefrontLayout current="collections">
        <div class="mb-3 flex flex-wrap items-center justify-between gap-x-3">
            <h1 class="text-2xl leading-tight font-semibold tracking-tight sm:text-3xl">Collections</h1>
            <Link
                href="/products"
                class="inline-flex min-h-10 items-center rounded-md text-sm font-semibold underline underline-offset-4 hover:text-shop-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
            >
                Shop all products
            </Link>
        </div>
        <CollectionGrid v-if="collections.length" :collections="collections" heading="h2" />
        <p v-else class="rounded-xl border border-shop-line bg-shop-surface p-3 text-sm text-shop-muted">
            No collections available yet.
        </p>
    </StorefrontLayout>
</template>
