<script setup lang="ts">
import { Head, Link, router, usePage } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';
import { formatMoney } from '../../lib/format-money';
import AdminDialog from './AdminDialog.vue';
import AdminProductEditor from './AdminProductEditor.vue';
import AdminProductImage from './AdminProductImage.vue';
import AdminShell from './AdminShell.vue';
import AdminVariantEditor from './AdminVariantEditor.vue';
import type { AdminProductsProps } from './admin.types';
import { inputClass, panelClass, primaryButton, secondaryButton, textLink } from './admin.ui';

const props = defineProps<AdminProductsProps>();
const search = ref('');
const editorOpen = ref(new URLSearchParams(usePage().url.split('?')[1]).get('create') === '1');
const selectedId = ref<number | null>(null);
const notice = ref('');
const selected = computed(() => props.products.find((product) => product.id === selectedId.value));
const isFiltered = computed(() => Boolean(props.filters.search || props.filters.collection || props.filters.status));
const tabs = computed(() => [
    { status: '', label: 'All', count: props.counts.all },
    { status: 'active', label: 'Visible', count: props.counts.active },
    { status: 'inactive', label: 'Hidden', count: props.counts.inactive },
]);

watch(
    () => props.filters.search,
    (value) => (search.value = value ?? ''),
    { immediate: true },
);

function query(changes: Partial<AdminProductsProps['filters']> = {}, page = 1) {
    const filters = { ...props.filters, ...changes };
    return {
        search: filters.search || undefined,
        collection: filters.collection || undefined,
        status: filters.status || undefined,
        sort: filters.sort || undefined,
        page: page > 1 ? page : undefined,
    };
}

function applyFilters(changes: Partial<AdminProductsProps['filters']>) {
    notice.value = '';
    router.get('/admin/products', query(changes), { preserveState: true, preserveScroll: true });
}

function selectedValue(event: Event) {
    return (event.target as HTMLSelectElement).value;
}

function openEditor(id: number | null) {
    notice.value = '';
    selectedId.value = id;
    editorOpen.value = true;
}

function created() {
    editorOpen.value = false;
    notice.value = 'Product created.';
}

watch(selected, (product) => {
    if (!product && selectedId.value !== null) editorOpen.value = false;
});
</script>

<template>
    <Head title="Products" />
    <AdminShell current="products">
        <div class="flex flex-wrap items-start justify-between gap-4">
            <div>
                <h1 class="text-3xl font-semibold tracking-tight sm:text-4xl">Products</h1>
            </div>
            <button :class="primaryButton" type="button" @click="openEditor(null)">Add product</button>
        </div>

        <p v-if="notice" role="status" class="mt-4 font-semibold text-shop-accent">{{ notice }}</p>

        <div :class="[panelClass, 'mt-5']">
            <div class="flex flex-col gap-3 border-b border-shop-line p-3 lg:flex-row lg:items-center">
                <nav aria-label="Product visibility">
                    <ul class="flex flex-wrap gap-1">
                        <li v-for="tab in tabs" :key="tab.status">
                            <Link
                                href="/admin/products"
                                :data="query({ status: tab.status })"
                                :aria-current="(filters.status ?? '') === tab.status ? 'page' : undefined"
                                class="inline-flex min-h-11 items-center gap-1.5 rounded-full px-3 text-sm font-semibold hover:bg-shop-tint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent aria-[current]:bg-shop-ink aria-[current]:text-white"
                            >
                                {{ tab.label }} <span class="font-normal tabular-nums">{{ tab.count }}</span>
                            </Link>
                        </li>
                    </ul>
                </nav>
                <div class="grid grid-cols-2 gap-2 max-lg:order-first lg:ml-auto lg:flex">
                    <form
                        role="search"
                        class="col-span-2 lg:w-64"
                        @submit.prevent="applyFilters({ search: search.trim() })"
                    >
                        <input
                            v-model="search"
                            type="search"
                            maxlength="160"
                            enterkeyhint="search"
                            aria-label="Search products"
                            placeholder="Search by name"
                            :class="inputClass"
                        />
                    </form>
                    <select
                        :value="filters.collection ?? ''"
                        aria-label="Collection"
                        :class="[inputClass, 'lg:w-48']"
                        @change="applyFilters({ collection: selectedValue($event) })"
                    >
                        <option value="">All collections</option>
                        <option v-for="item in collections" :key="item.id" :value="item.slug">{{ item.name }}</option>
                    </select>
                    <select
                        :value="filters.sort ?? 'recent'"
                        aria-label="Sort by"
                        :class="[inputClass, 'lg:w-32']"
                        @change="applyFilters({ sort: selectedValue($event) })"
                    >
                        <option value="recent">Newest</option>
                        <option value="name">Name</option>
                    </select>
                </div>
            </div>

            <div v-if="!products.length" class="flex flex-wrap items-center gap-x-4 px-4 py-6 sm:px-6">
                <p class="text-shop-muted">
                    {{
                        isFiltered
                            ? 'No products match these filters.'
                            : 'No products yet. Add a product to start the catalog.'
                    }}
                </p>
                <Link v-if="isFiltered" href="/admin/products" :class="textLink">Clear filters</Link>
            </div>
            <template v-else>
                <ul
                    aria-label="Products"
                    class="grid grid-cols-2 gap-2 p-2 sm:gap-3 sm:p-3 md:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5"
                >
                    <li v-for="product in products" :key="product.id" class="min-w-0">
                        <button
                            type="button"
                            :title="product.name"
                            class="group flex h-full w-full cursor-pointer flex-col overflow-hidden rounded-xl border border-shop-line bg-shop-surface text-left hover:border-shop-control focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                            @click="openEditor(product.id)"
                        >
                            <span class="relative grid h-36 w-full place-items-center bg-shop-canvas">
                                <img
                                    v-if="product.image_path"
                                    :src="product.image_path"
                                    alt=""
                                    loading="lazy"
                                    class="absolute inset-0 size-full object-contain"
                                />
                                <span v-else class="text-xs text-shop-muted">No image</span>
                            </span>
                            <span class="flex w-full flex-1 flex-col justify-between gap-2 p-2.5">
                                <span
                                    class="line-clamp-2 text-sm font-semibold wrap-anywhere group-hover:text-shop-accent"
                                    >{{ product.name }}</span
                                >
                                <span class="flex flex-wrap items-center justify-between gap-1">
                                    <span class="text-sm text-shop-muted tabular-nums">{{
                                        formatMoney(product.price_cents, currency)
                                    }}</span>
                                    <span
                                        class="rounded-full px-2.5 py-0.5 text-xs font-semibold"
                                        :class="
                                            product.is_active
                                                ? 'bg-green-100 text-green-800'
                                                : 'bg-slate-100 text-slate-600'
                                        "
                                        >{{ product.is_active ? 'Visible' : 'Hidden' }}</span
                                    >
                                </span>
                            </span>
                        </button>
                    </li>
                </ul>
                <div class="flex flex-wrap items-center justify-between gap-3 border-t border-shop-line px-4 py-3">
                    <p class="text-sm text-shop-muted tabular-nums">
                        {{ pagination.from }}–{{ pagination.to }} of {{ pagination.total }}
                        {{ pagination.total === 1 ? 'product' : 'products' }}
                    </p>
                    <nav v-if="pagination.last_page > 1" aria-label="Product pages" class="flex gap-2">
                        <Link
                            v-if="pagination.page > 1"
                            href="/admin/products"
                            :data="query({}, pagination.page - 1)"
                            :class="secondaryButton"
                            >Previous</Link
                        >
                        <Link
                            v-if="pagination.page < pagination.last_page"
                            href="/admin/products"
                            :data="query({}, pagination.page + 1)"
                            :class="secondaryButton"
                            >Next</Link
                        >
                    </nav>
                </div>
            </template>
        </div>

        <AdminDialog v-model:open="editorOpen" :title="selected?.name ?? 'Add product'">
            <template v-if="selected">
                <section aria-labelledby="listing-details">
                    <h3 id="listing-details" class="mb-3 text-lg font-semibold">Listing details</h3>
                    <AdminProductEditor
                        :key="selected.id"
                        :product="selected"
                        :currency="currency"
                        :collections="collections"
                    />
                </section>
                <section aria-labelledby="cover-image" class="border-t border-shop-line pt-5">
                    <h3 id="cover-image" class="mb-3 text-lg font-semibold">Cover image</h3>
                    <AdminProductImage :key="selected.id" :product="selected" />
                </section>
                <section aria-labelledby="product-variants" class="border-t border-shop-line pt-5">
                    <h3 id="product-variants" class="mb-2 text-lg font-semibold">Variants</h3>
                    <p class="mb-3 text-sm text-shop-muted">
                        Hidden variants stay in past orders but cannot be selected by shoppers.
                    </p>
                    <ul
                        v-if="selected.variants.length"
                        class="mb-3 divide-y divide-shop-line border-b border-shop-line"
                    >
                        <li v-for="variant in selected.variants" :key="variant.id" class="py-3 first:pt-0">
                            <AdminVariantEditor :product-id="selected.id" :variant="variant" />
                        </li>
                    </ul>
                    <AdminVariantEditor :key="selected.id" :product-id="selected.id" />
                </section>
            </template>
            <AdminProductEditor
                v-else-if="selectedId === null"
                :currency="currency"
                :collections="collections"
                @created="created"
            />
        </AdminDialog>
    </AdminShell>
</template>
