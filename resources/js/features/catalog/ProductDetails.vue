<script setup lang="ts">
import { Head, Link, useForm, usePage } from '@inertiajs/vue3';
import { ref } from 'vue';
import StorefrontLayout from '../../layouts/StorefrontLayout.vue';
import { formatMoney } from '../../lib/format-money';
import { acknowledgeAdd, overlayHeaders } from '../cart/cart-overlay';
import QuantityStepper from '../cart/QuantityStepper.vue';
import { catalogReturnUrl } from './catalog-url';
import type { CatalogProduct, ProductSuggestions } from './catalog.types';
import ProductGrid from './ProductGrid.vue';
import ProductMedia from './ProductMedia.vue';

const props = defineProps<{
    product: CatalogProduct;
    suggestions: ProductSuggestions[];
    currency: string;
    status?: string | null;
}>();

const backUrl = catalogReturnUrl(usePage().url);
const browsing = backUrl.slice('/products'.length);
const selectedOption = ref('');
const sized = props.product.category === 'shirt';
const form = useForm({
    product_id: props.product.id,
    variant_id: null as number | null,
    quantity: 1,
});

function addToCart() {
    const variant = props.product.variants.find(({ id }) => String(id) === selectedOption.value);
    if (!variant && (props.product.requires_variant || selectedOption.value !== '')) {
        form.setError('variant_id', sized ? 'Choose a size.' : 'Choose an available option.');
        return;
    }

    form.variant_id = variant?.id ?? null;
    form.post('/cart/items', {
        headers: overlayHeaders,
        preserveScroll: true,
        onStart: () => acknowledgeAdd(false),
        // A refused add still redirects successfully, with the reason in `status`.
        onSuccess: (page) => acknowledgeAdd(!page.props.status),
    });
}
</script>

<template>
    <Head :title="product.name" />
    <StorefrontLayout current="product">
        <Link
            :href="backUrl"
            class="mb-4 inline-flex min-h-11 items-center gap-2 rounded-lg pr-2 text-sm font-semibold text-shop-accent hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent sm:mb-6"
        >
            <svg
                aria-hidden="true"
                viewBox="0 0 20 20"
                fill="none"
                stroke="currentColor"
                stroke-width="1.5"
                class="size-4"
            >
                <path d="M16 10H5m4-4-4 4 4 4" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
            Back to shop
        </Link>
        <div class="grid items-start gap-6 lg:grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)] lg:gap-12">
            <div class="overflow-hidden rounded-2xl border border-shop-line">
                <ProductMedia :src="product.image_path" :alt="product.name" eager />
            </div>
            <section class="min-w-0 rounded-2xl border border-shop-line bg-shop-surface p-5 sm:p-8">
                <h1 class="text-3xl leading-tight font-semibold tracking-tight wrap-break-word sm:text-4xl">
                    {{ product.name }}
                </h1>
                <p class="mt-3 text-xl font-semibold text-shop-accent tabular-nums">
                    {{ formatMoney(product.price_cents, currency) }}
                </p>
                <p
                    v-if="product.description"
                    class="mt-4 leading-relaxed wrap-break-word whitespace-pre-line text-shop-muted"
                >
                    {{ product.description }}
                </p>
                <div class="mt-6 border-t border-shop-line pt-5">
                    <div role="status">
                        <p v-if="status" class="mb-4 rounded-lg bg-shop-tint px-3 py-2 text-sm text-shop-ink">
                            {{ status }}
                        </p>
                    </div>
                    <p v-if="product.requires_variant && product.variants.length === 0" class="font-semibold">
                        This product is currently unavailable.
                    </p>
                    <form v-else class="grid gap-4" @submit.prevent="addToCart">
                        <fieldset
                            v-if="sized && product.variants.length"
                            class="min-w-0"
                            :aria-describedby="form.errors.variant_id ? 'variant-error' : undefined"
                        >
                            <legend class="mb-1.5 text-sm font-semibold">Size</legend>
                            <div class="flex flex-wrap gap-2">
                                <label v-for="variant in product.variants" :key="variant.id" class="cursor-pointer">
                                    <input
                                        v-model="selectedOption"
                                        type="radio"
                                        name="variant_id"
                                        :value="String(variant.id)"
                                        :required="product.requires_variant"
                                        class="peer sr-only"
                                        @change="form.clearErrors('variant_id')"
                                    />
                                    <span
                                        class="grid min-h-11 min-w-11 place-items-center rounded-lg border border-shop-control bg-shop-surface px-3 font-semibold peer-checked:border-shop-accent peer-checked:bg-shop-accent peer-checked:text-white peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-shop-accent"
                                    >
                                        {{ variant.name }}
                                    </span>
                                </label>
                            </div>
                            <p
                                v-if="form.errors.variant_id"
                                id="variant-error"
                                role="alert"
                                class="mt-1.5 text-sm text-shop-error"
                            >
                                {{ form.errors.variant_id }}
                            </p>
                        </fieldset>
                        <div v-else-if="product.variants.length" class="grid gap-1.5">
                            <label for="variant" class="text-sm font-semibold">
                                Option
                                <span v-if="!product.requires_variant" class="font-normal text-shop-muted"
                                    >(optional)</span
                                >
                            </label>
                            <select
                                id="variant"
                                v-model="selectedOption"
                                name="variant_id"
                                :required="product.requires_variant"
                                :aria-invalid="form.errors.variant_id ? 'true' : undefined"
                                :aria-describedby="form.errors.variant_id ? 'variant-error' : undefined"
                                class="min-h-11 w-full rounded-lg border border-shop-control bg-shop-surface px-3 text-shop-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                            >
                                <option value="" :disabled="product.requires_variant">
                                    {{ product.requires_variant ? 'Choose an option' : 'No option' }}
                                </option>
                                <option
                                    v-for="variant in product.variants"
                                    :key="variant.id"
                                    :value="String(variant.id)"
                                >
                                    {{ variant.name }}
                                </option>
                            </select>
                            <p
                                v-if="form.errors.variant_id"
                                id="variant-error"
                                role="alert"
                                class="text-sm text-shop-error"
                            >
                                {{ form.errors.variant_id }}
                            </p>
                        </div>
                        <div class="grid justify-items-start gap-1.5">
                            <label for="quantity" class="text-sm font-semibold">Quantity</label>
                            <QuantityStepper
                                id="quantity"
                                v-model="form.quantity"
                                :invalid="Boolean(form.errors.quantity)"
                                :describedby="form.errors.quantity ? 'quantity-error' : undefined"
                            />
                            <p
                                v-if="form.errors.quantity"
                                id="quantity-error"
                                role="alert"
                                class="text-sm text-shop-error"
                            >
                                {{ form.errors.quantity }}
                            </p>
                        </div>
                        <p
                            v-if="form.errors.product_id"
                            role="alert"
                            class="rounded-lg bg-shop-error-bg p-3 text-sm text-shop-error"
                        >
                            {{ form.errors.product_id }}
                        </p>
                        <button
                            type="submit"
                            :disabled="form.processing"
                            class="inline-flex min-h-12 w-full cursor-pointer items-center justify-center rounded-lg bg-shop-accent px-5 py-2.5 font-semibold text-white hover:bg-shop-accent-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent disabled:cursor-wait disabled:opacity-70"
                        >
                            {{ form.processing ? 'Adding to cart…' : 'Add to cart' }}
                        </button>
                    </form>
                </div>
            </section>
        </div>

        <section
            v-for="(row, index) in suggestions"
            :key="row.title"
            :aria-labelledby="`suggestions-${index}`"
            class="mt-8 min-w-0"
        >
            <div class="mb-1 flex flex-wrap items-center justify-between gap-x-3">
                <h2 :id="`suggestions-${index}`" class="text-base font-semibold wrap-break-word sm:text-lg">
                    {{ row.title }}
                </h2>
                <Link
                    :href="row.href"
                    :aria-label="`View all: ${row.title}`"
                    class="inline-flex min-h-10 items-center rounded-md text-sm font-semibold underline underline-offset-4 hover:text-shop-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                >
                    View all
                </Link>
            </div>
            <ProductGrid
                :products="row.products"
                :currency="currency"
                :browsing="browsing"
                compact
                class="max-lg:[&>li:nth-child(n+5)]:hidden sm:max-md:[&>li:nth-child(n+4)]:hidden"
            />
        </section>
    </StorefrontLayout>
</template>
