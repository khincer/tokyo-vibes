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
import { fieldClass, inputClass, panelClass, primaryButton, secondaryButton } from './admin.ui';

const props = defineProps<AdminProductsProps>();
const search = ref('');
const collection = ref('');
const status = ref('');
const sort = ref('recent');
const editorOpen = ref(new URLSearchParams(usePage().url.split('?')[1]).get('create') === '1');
const selectedId = ref<number | null>(null);
const notice = ref('');
const selected = computed(() => props.products.find((product) => product.id === selectedId.value));
const isFiltered = computed(() => Boolean(props.filters.search || props.filters.collection || props.filters.status));

watch(
    () => props.filters,
    (filters) => {
        search.value = filters.search ?? '';
        collection.value = filters.collection ?? '';
        status.value = filters.status ?? '';
        sort.value = filters.sort ?? 'recent';
    },
    { immediate: true },
);

function applyFilters() {
    router.get('/admin/products', {
        search: search.value || undefined,
        collection: collection.value || undefined,
        status: status.value || undefined,
        sort: sort.value,
    });
}

function pageQuery(page: number) {
    return {
        search: props.filters.search || undefined,
        collection: props.filters.collection || undefined,
        status: props.filters.status || undefined,
        sort: props.filters.sort || undefined,
        page,
    };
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
                <p class="mt-2 text-shop-muted">Manage listings, photos, variants, and collections.</p>
            </div>
            <button :class="primaryButton" type="button" @click="openEditor(null)">Add product</button>
        </div>

        <p v-if="notice" role="status" class="mt-4 font-semibold text-shop-accent">{{ notice }}</p>
        <form
            aria-label="Filter products"
            class="mt-6 grid items-end gap-3 border-y border-shop-line py-4 sm:grid-cols-2 lg:grid-cols-[2fr_1fr_1fr_1fr_auto]"
            @submit.prevent="applyFilters"
        >
            <label :class="fieldClass">
                <span class="text-sm font-semibold">Search by name</span>
                <input v-model.trim="search" type="search" maxlength="160" :class="inputClass" />
            </label>
            <label :class="fieldClass">
                <span class="text-sm font-semibold">Collection</span>
                <select v-model="collection" :class="inputClass">
                    <option value="">All collections</option>
                    <option v-for="item in collections" :key="item.id" :value="item.slug">{{ item.name }}</option>
                </select>
            </label>
            <label :class="fieldClass">
                <span class="text-sm font-semibold">Visibility</span>
                <select v-model="status" :class="inputClass">
                    <option value="">All products</option>
                    <option value="active">Visible</option>
                    <option value="inactive">Hidden</option>
                </select>
            </label>
            <label :class="fieldClass">
                <span class="text-sm font-semibold">Sort by</span>
                <select v-model="sort" :class="inputClass">
                    <option value="recent">Newest</option>
                    <option value="name">Name</option>
                </select>
            </label>
            <div class="flex flex-wrap gap-2">
                <button type="submit" :class="secondaryButton">Apply filters</button>
                <Link v-if="isFiltered && products.length" href="/admin/products" :class="secondaryButton"
                    >Clear filters</Link
                >
            </div>
        </form>

        <p class="my-4 text-sm text-shop-muted">
            {{ pagination.total }} {{ pagination.total === 1 ? 'product' : 'products' }}
        </p>
        <p v-if="!products.length" :class="[panelClass, 'p-5 text-shop-muted']">
            {{
                isFiltered ? 'No products match these filters.' : 'No products yet. Add a product to start the catalog.'
            }}
            <Link v-if="isFiltered" href="/admin/products" :class="[secondaryButton, 'ml-2']">Clear filters</Link>
        </p>
        <ul v-else class="grid grid-cols-1 gap-4 min-[420px]:grid-cols-2 md:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5">
            <li v-for="product in products" :key="product.id" class="min-w-0">
                <button
                    type="button"
                    :class="[
                        panelClass,
                        'group flex h-full w-full cursor-pointer flex-col overflow-hidden text-left hover:border-shop-control focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent',
                    ]"
                    @click="openEditor(product.id)"
                >
                    <div class="relative grid aspect-[4/3] w-full place-items-center bg-shop-tint">
                        <img
                            v-if="product.image_path"
                            :src="product.image_path"
                            alt=""
                            loading="lazy"
                            class="absolute inset-0 size-full object-cover"
                        />
                        <span v-else class="text-xs text-shop-muted">No image</span>
                    </div>
                    <div class="grid w-full flex-1 gap-1 p-3">
                        <span class="font-semibold wrap-break-word group-hover:text-shop-accent">{{
                            product.name
                        }}</span>
                        <span class="text-sm text-shop-muted tabular-nums">{{
                            formatMoney(product.price_cents, currency)
                        }}</span>
                        <span :class="product.is_active ? 'text-shop-accent' : 'text-shop-muted'" class="mt-1 text-xs">
                            {{ product.is_active ? 'Visible' : 'Hidden' }}
                        </span>
                    </div>
                </button>
            </li>
        </ul>

        <nav v-if="pagination.last_page > 1" aria-label="Product pages" class="mt-6 flex flex-wrap items-center gap-3">
            <Link
                v-if="pagination.page > 1"
                href="/admin/products"
                :data="pageQuery(pagination.page - 1)"
                :class="secondaryButton"
            >
                Previous
            </Link>
            <span class="text-sm text-shop-muted">Page {{ pagination.page }} of {{ pagination.last_page }}</span>
            <Link
                v-if="pagination.page < pagination.last_page"
                href="/admin/products"
                :data="pageQuery(pagination.page + 1)"
                :class="secondaryButton"
            >
                Next
            </Link>
        </nav>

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
