<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';
import StorefrontLayout from '../../layouts/StorefrontLayout.vue';
import type { CatalogPageProps } from './catalog.types';
import { catalogQuery, catalogUrl } from './catalog-url';
import { categories } from './categories';
import ProductGrid from './ProductGrid.vue';

const props = defineProps<CatalogPageProps>();
const search = ref(props.filters.search ?? '');
const category = ref(props.filters.category ?? '');
const collection = ref(props.filters.collection ?? '');
const sort = ref(props.filters.sort ?? '');
const filtering = ref(false);

watch(
    () => props.filters,
    (filters) => {
        search.value = filters.search ?? '';
        category.value = filters.category ?? '';
        collection.value = filters.collection ?? '';
        sort.value = filters.sort ?? '';
    },
);

const activeCollection = computed(() => props.collections.find(({ slug }) => slug === props.filters.collection));
const browsing = computed(() => catalogQuery(props.filters, props.pagination.page));
const hasFilters = computed(() => Boolean(props.filters.search || props.filters.category || props.filters.collection));
const control =
    'min-h-11 w-full rounded-lg border border-shop-control bg-shop-surface px-3 py-2 text-base focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent';
const pageLink =
    'inline-flex min-h-11 items-center rounded-lg border border-shop-control bg-shop-surface px-3 font-semibold hover:bg-shop-tint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent';

function applyFilters() {
    if (filtering.value) return;
    router.get(
        catalogUrl({
            search: search.value,
            category: category.value,
            collection: collection.value,
            sort: sort.value,
        }),
        {},
        {
            preserveState: true,
            preserveScroll: true,
            onStart: () => (filtering.value = true),
            onFinish: () => (filtering.value = false),
        },
    );
}
</script>

<template>
    <Head :title="activeCollection?.name ?? 'Shop'" />
    <StorefrontLayout current="catalog">
        <div class="mb-6 border-b border-shop-line pb-5 sm:mb-8">
            <h1 class="text-4xl leading-tight font-semibold tracking-tight wrap-break-word sm:text-5xl">
                {{ activeCollection?.name ?? 'Shop the collection' }}
            </h1>
            <p v-if="activeCollection?.description" class="mt-3 max-w-prose wrap-break-word text-shop-muted">
                {{ activeCollection.description }}
            </p>
        </div>

        <div class="grid gap-6 lg:grid-cols-[13rem_minmax(0,1fr)] lg:gap-8">
            <aside aria-labelledby="filter-heading">
                <form
                    action="/"
                    method="get"
                    class="grid gap-4 rounded-xl border border-shop-line bg-shop-surface p-4"
                    @submit.prevent="applyFilters"
                >
                    <h2 id="filter-heading" class="font-semibold">Filters</h2>
                    <div class="grid min-w-0 gap-1">
                        <label for="catalog-search" class="text-sm font-semibold">Search products</label>
                        <input
                            id="catalog-search"
                            v-model="search"
                            :class="control"
                            name="search"
                            type="search"
                            maxlength="120"
                        />
                    </div>
                    <div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-1">
                        <div class="grid min-w-0 gap-1">
                            <label for="catalog-category" class="text-sm font-semibold">Category</label>
                            <select id="catalog-category" v-model="category" :class="control" name="category">
                                <option value="">All categories</option>
                                <option v-for="entry in categories" :key="entry.value" :value="entry.value">
                                    {{ entry.label }}
                                </option>
                            </select>
                        </div>
                        <div class="grid min-w-0 gap-1">
                            <label for="catalog-collection" class="text-sm font-semibold">Collection</label>
                            <select id="catalog-collection" v-model="collection" :class="control" name="collection">
                                <option value="">All collections</option>
                                <option v-for="entry in collections" :key="entry.id" :value="entry.slug">
                                    {{ entry.name }}
                                </option>
                                <option v-if="filters.collection && !activeCollection" :value="filters.collection">
                                    Unavailable collection
                                </option>
                            </select>
                        </div>
                        <div class="grid min-w-0 gap-1">
                            <label for="catalog-sort" class="text-sm font-semibold">Sort by</label>
                            <select id="catalog-sort" v-model="sort" :class="control" name="sort">
                                <option value="">Name (A–Z)</option>
                                <option value="recent">Most recent</option>
                            </select>
                        </div>
                    </div>
                    <div class="flex flex-wrap items-center gap-2">
                        <button
                            type="submit"
                            :aria-disabled="filtering"
                            class="min-h-11 rounded-lg bg-shop-accent px-3 text-sm font-semibold text-white hover:bg-shop-accent-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent aria-disabled:opacity-70"
                        >
                            Apply filters
                        </button>
                        <Link
                            v-if="hasFilters || filters.sort"
                            href="/products"
                            class="inline-flex min-h-11 items-center rounded-lg px-2 text-sm font-semibold underline underline-offset-4 hover:text-shop-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                        >
                            Clear
                        </Link>
                    </div>
                </form>
            </aside>

            <section aria-labelledby="catalog-results" class="min-w-0" :aria-busy="filtering">
                <h2 id="catalog-results" class="sr-only">Products</h2>
                <p class="mb-3 text-sm text-shop-muted" role="status">
                    {{ pagination.total }} {{ pagination.total === 1 ? 'product' : 'products' }}
                </p>

                <div v-if="!products.length" class="rounded-2xl border border-shop-line bg-shop-surface px-6 py-8">
                    <h3 class="text-xl font-semibold">
                        {{ hasFilters ? 'No matching products' : 'No products available yet' }}
                    </h3>
                    <p class="mt-2 text-shop-muted">
                        {{
                            hasFilters
                                ? 'Try a different search, category or collection.'
                                : 'Check back later to browse the shop.'
                        }}
                    </p>
                </div>
                <ProductGrid v-else :products="products" :currency="currency" :browsing="browsing" eager />

                <nav
                    v-if="pagination.last_page > 1"
                    aria-label="Product pages"
                    class="mt-5 flex flex-wrap items-center gap-3"
                >
                    <Link v-if="pagination.page > 1" :href="catalogUrl(filters, pagination.page - 1)" :class="pageLink">
                        Previous
                    </Link>
                    <span class="px-1 text-sm text-shop-muted tabular-nums">
                        Page {{ pagination.page }} of {{ pagination.last_page }}
                    </span>
                    <Link
                        v-if="pagination.page < pagination.last_page"
                        :href="catalogUrl(filters, pagination.page + 1)"
                        :class="pageLink"
                    >
                        Next
                    </Link>
                </nav>
            </section>
        </div>
    </StorefrontLayout>
</template>
