<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { formatMoney } from '../../lib/format-money';
import type { CatalogProduct } from './catalog.types';
import ProductMedia from './ProductMedia.vue';

defineProps<{
    products: CatalogProduct[];
    currency: string;
    eager?: boolean;
    compact?: boolean;
    browsing?: string;
}>();
</script>

<template>
    <ul
        class="grid"
        :class="
            compact
                ? 'grid-cols-2 gap-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5'
                : 'grid-cols-1 gap-4 min-[28rem]:grid-cols-2 xl:grid-cols-3'
        "
    >
        <li v-for="(product, index) in products" :key="product.id" class="min-w-0">
            <Link
                :href="`/products/${encodeURIComponent(product.slug)}${browsing ?? ''}`"
                class="group block h-full overflow-hidden border border-shop-line bg-shop-surface hover:border-shop-control focus-visible:outline-2 focus-visible:outline-offset-3 focus-visible:outline-shop-accent"
                :class="compact ? 'rounded-xl' : 'rounded-2xl'"
            >
                <ProductMedia
                    :src="product.image_path"
                    alt=""
                    :eager="eager && index === 0"
                    class="[&_img]:transition-transform [&_img]:duration-180 motion-safe:group-hover:[&_img]:scale-104"
                />
                <div
                    class="flex items-start justify-between"
                    :class="compact ? 'gap-2 px-2.5 py-2' : 'gap-3 p-4 sm:p-5'"
                >
                    <div class="min-w-0">
                        <h3
                            class="leading-snug font-semibold wrap-break-word group-hover:text-shop-accent"
                            :class="compact ? 'text-sm' : 'text-lg'"
                        >
                            {{ product.name }}
                        </h3>
                        <p class="text-shop-muted tabular-nums" :class="compact ? 'mt-0.5 text-xs' : 'mt-1'">
                            {{ formatMoney(product.price_cents, currency) }}
                        </p>
                    </div>
                    <svg
                        v-if="!compact"
                        aria-hidden="true"
                        viewBox="0 0 20 20"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="1.5"
                        class="mt-0.5 size-5 shrink-0 text-shop-accent"
                    >
                        <path d="M4 10h11m-4-4 4 4-4 4" stroke-linecap="round" stroke-linejoin="round" />
                    </svg>
                </div>
            </Link>
        </li>
    </ul>
</template>
