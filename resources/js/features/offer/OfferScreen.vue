<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import StorefrontLayout from '../../layouts/StorefrontLayout.vue';
import { catalogUrl } from '../catalog/catalog-url';
import CategoryRow from '../catalog/CategoryRow.vue';
import ProductGrid from '../catalog/ProductGrid.vue';
import CollectionGrid from '../collections/CollectionGrid.vue';
import OfferCarousel from './OfferCarousel.vue';
import type { OfferPageProps } from './offer.types';

defineProps<OfferPageProps>();
</script>

<template>
    <Head title="Tokyo Vibes" />
    <StorefrontLayout current="offer">
        <div class="grid min-w-0 gap-4">
            <div class="grid min-w-0">
                <template v-if="slides.length">
                    <h1 class="sr-only">Tokyo Vibes</h1>
                    <OfferCarousel :slides="slides" />
                </template>
                <div
                    v-else
                    class="grid min-h-40 content-center justify-items-start gap-2 rounded-xl border border-shop-line bg-shop-tint px-4 py-5 sm:min-h-48 sm:px-6"
                >
                    <h1 class="text-2xl leading-tight font-semibold tracking-tight sm:text-3xl">Tokyo Vibes</h1>
                    <Link
                        :href="catalogUrl({ sort: 'recent' })"
                        class="inline-flex min-h-10 items-center rounded-md bg-shop-accent px-3 text-sm font-semibold text-white hover:bg-shop-accent-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                    >
                        Browse the shop
                    </Link>
                </div>
            </div>

            <section aria-labelledby="recent-heading" class="min-w-0">
                <div class="mb-1 flex flex-wrap items-center justify-between gap-x-3">
                    <h2 id="recent-heading" class="text-base font-semibold sm:text-lg">Latest products</h2>
                    <Link
                        :href="catalogUrl({ sort: 'recent' })"
                        aria-label="Show more latest products"
                        class="inline-flex min-h-10 items-center rounded-md text-sm font-semibold underline underline-offset-4 hover:text-shop-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                    >
                        Show more
                    </Link>
                </div>
                <ProductGrid
                    v-if="products.length"
                    :products="products.slice(0, 5)"
                    :currency="currency"
                    :eager="!slides.length"
                    compact
                />
                <p v-else class="rounded-xl border border-shop-line bg-shop-surface px-3 py-2 text-sm text-shop-muted">
                    No products available yet.
                </p>
            </section>

            <section aria-labelledby="collections-heading" class="min-w-0">
                <div class="mb-1 flex flex-wrap items-center justify-between gap-x-3">
                    <h2 id="collections-heading" class="text-base font-semibold sm:text-lg">Collections</h2>
                    <Link
                        href="/collections"
                        class="inline-flex min-h-10 items-center rounded-md text-sm font-semibold underline underline-offset-4 hover:text-shop-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                    >
                        View all collections
                    </Link>
                </div>
                <CollectionGrid v-if="collections.length" :collections="collections.slice(0, 3)" heading="h3" />
                <p v-else class="rounded-xl border border-shop-line bg-shop-surface px-3 py-2 text-sm text-shop-muted">
                    No collections available yet.
                </p>
            </section>

            <section aria-labelledby="categories-heading" class="min-w-0">
                <h2 id="categories-heading" class="mb-2 text-base font-semibold sm:text-lg">Shop by category</h2>
                <CategoryRow :stocked="stockedCategories" />
            </section>
        </div>
    </StorefrontLayout>
</template>
