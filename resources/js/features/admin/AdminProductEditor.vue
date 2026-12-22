<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { ref, useId } from 'vue';
import { categories } from '../catalog/categories';
import AdminFieldError from './AdminFieldError.vue';
import type { AdminCollection, AdminProduct } from './admin.types';
import { dialogActions, checkboxClass, fieldClass, inputClass, primaryButton, secondaryButton } from './admin.ui';

const props = defineProps<{ currency: string; collections: AdminCollection[]; product?: AdminProduct }>();
const emit = defineEmits<{ created: [] }>();
const id = useId();
const price = ref<number | string>(props.product ? props.product.price_cents / 100 : '');
const form = useForm({
    name: props.product?.name ?? '',
    description: props.product?.description ?? '',
    category: props.product?.category ?? 'shirt',
    price_cents: props.product?.price_cents ?? 0,
    requires_variant: props.product?.requires_variant ?? false,
    is_active: props.product?.is_active ?? false,
    collection_ids: [...(props.product?.collection_ids ?? [])],
    image: null as File | null,
});
const visibility = useForm({ is_active: Boolean(props.product?.is_active) });

function save() {
    if (price.value === '') return;
    form.price_cents = Math.round(Number(price.value) * 100);
    if (props.product) {
        form.transform(({ is_active: _active, image: _image, ...fields }) => fields).patch(
            '/admin/products/' + props.product.id,
            {
                preserveScroll: true,
            },
        );
    } else {
        form.post('/admin/products', {
            preserveScroll: true,
            onSuccess: () => {
                emit('created');
            },
        });
    }
}

function pickImage(event: Event) {
    form.image = (event.target as HTMLInputElement).files?.[0] ?? null;
}

function toggleVisibility() {
    if (!props.product) return;
    visibility.is_active = !props.product.is_active;
    visibility.patch('/admin/products/' + props.product.id, { preserveScroll: true });
}
</script>

<template>
    <form class="grid gap-4" @submit.prevent="save">
        <p v-if="product" class="text-sm text-shop-muted wrap-break-word">
            Shop URL: <code>/products/{{ product.slug }}</code>
        </p>
        <div class="grid gap-4 sm:grid-cols-[minmax(0,1fr)_minmax(8rem,0.55fr)]">
            <div :class="fieldClass">
                <label :for="id + '-name'" class="text-sm font-semibold">Product name</label>
                <input
                    :id="id + '-name'"
                    v-model="form.name"
                    :class="inputClass"
                    name="name"
                    required
                    maxlength="160"
                    :aria-invalid="Boolean(form.errors.name)"
                    :aria-describedby="form.errors.name ? id + '-name-error' : undefined"
                />
                <AdminFieldError :id="id + '-name-error'" :message="form.errors.name" />
            </div>
            <div :class="fieldClass">
                <label :for="id + '-price'" class="text-sm font-semibold"
                    >Price ({{ currency === 'NIO' ? 'C$' : currency }})</label
                >
                <input
                    :id="id + '-price'"
                    v-model="price"
                    :class="inputClass"
                    name="price"
                    type="number"
                    inputmode="decimal"
                    step="0.01"
                    min="0"
                    max="1000000"
                    required
                    :aria-invalid="Boolean(form.errors.price_cents)"
                    :aria-describedby="form.errors.price_cents ? id + '-price-error' : undefined"
                />
                <AdminFieldError :id="id + '-price-error'" :message="form.errors.price_cents" />
            </div>
        </div>
        <div :class="fieldClass">
            <label :for="id + '-category'" class="text-sm font-semibold">Category</label>
            <select
                :id="id + '-category'"
                v-model="form.category"
                :class="inputClass"
                name="category"
                required
                :aria-invalid="Boolean(form.errors.category)"
                :aria-describedby="form.errors.category ? id + '-category-error' : undefined"
            >
                <option v-for="category in categories" :key="category.value" :value="category.value">
                    {{ category.label }}
                </option>
            </select>
            <AdminFieldError :id="id + '-category-error'" :message="form.errors.category" />
        </div>
        <div v-if="!product" :class="fieldClass">
            <label :for="id + '-image'" class="text-sm font-semibold">
                Cover image <span class="font-normal text-shop-muted">(optional)</span>
            </label>
            <input
                :id="id + '-image'"
                type="file"
                accept="image/jpeg,image/png,image/webp"
                :class="inputClass"
                :aria-describedby="id + '-image-hint ' + id + '-image-error'"
                :aria-invalid="Boolean(form.errors.image)"
                @change="pickImage"
            />
            <p :id="id + '-image-hint'" class="text-sm text-shop-muted">JPEG, PNG, or WebP, up to 2 MB.</p>
            <AdminFieldError :id="id + '-image-error'" :message="form.errors.image" />
        </div>
        <fieldset v-if="collections.length" class="min-w-0 rounded-lg border border-shop-line px-3 pb-2">
            <legend class="px-1 text-sm font-semibold">Collections</legend>
            <div class="max-h-40 overflow-y-auto">
                <label
                    v-for="collection in collections"
                    :key="collection.id"
                    class="flex min-h-11 items-center gap-2 text-sm"
                >
                    <input
                        v-model="form.collection_ids"
                        type="checkbox"
                        :value="collection.id"
                        :class="checkboxClass"
                    />
                    <span class="wrap-break-word"
                        >{{ collection.name }}{{ collection.is_active ? '' : ' (hidden)' }}</span
                    >
                </label>
            </div>
            <AdminFieldError :id="id + '-collections-error'" :message="form.errors.collection_ids" />
        </fieldset>
        <div :class="fieldClass">
            <label :for="id + '-description'" class="text-sm font-semibold"
                >Description <span class="font-normal text-shop-muted">(optional)</span></label
            >
            <textarea
                :id="id + '-description'"
                v-model="form.description"
                :class="inputClass"
                name="description"
                rows="3"
                maxlength="4000"
                :aria-invalid="Boolean(form.errors.description)"
                :aria-describedby="form.errors.description ? id + '-description-error' : undefined"
            />
            <AdminFieldError :id="id + '-description-error'" :message="form.errors.description" />
        </div>
        <div class="flex flex-wrap gap-x-5">
            <p v-if="form.category === 'shirt'" class="w-full text-sm text-shop-muted">
                Shirts always require a size. S, M, L and XL are added automatically.
            </p>
            <label v-else class="flex min-h-11 items-center gap-2 text-sm font-semibold">
                <input
                    v-model="form.requires_variant"
                    :class="checkboxClass"
                    type="checkbox"
                    name="requires_variant"
                    :aria-invalid="Boolean(form.errors.requires_variant)"
                    :aria-describedby="form.errors.requires_variant ? id + '-requires-variant-error' : undefined"
                />
                Require a variant at checkout
            </label>
            <label v-if="!product" class="flex min-h-11 items-center gap-2 text-sm font-semibold">
                <input
                    v-model="form.is_active"
                    :class="checkboxClass"
                    type="checkbox"
                    name="is_active"
                    :aria-invalid="Boolean(form.errors.is_active)"
                    :aria-describedby="form.errors.is_active ? id + '-visibility-error' : undefined"
                />
                Publish in shop
            </label>
        </div>
        <AdminFieldError :id="id + '-requires-variant-error'" :message="form.errors.requires_variant" />
        <AdminFieldError v-if="!product" :id="id + '-visibility-error'" :message="form.errors.is_active" />
        <div :class="dialogActions">
            <button type="submit" :class="primaryButton" :disabled="form.processing || visibility.processing">
                {{
                    form.processing
                        ? 'Saving…'
                        : product
                          ? 'Save product'
                          : form.is_active
                            ? 'Publish product'
                            : 'Save as draft'
                }}
            </button>
            <button
                v-if="product"
                type="button"
                :class="secondaryButton"
                :disabled="visibility.processing || form.processing"
                @click="toggleVisibility"
            >
                {{ visibility.processing ? 'Saving…' : product.is_active ? 'Hide from shop' : 'Show in shop' }}
            </button>
            <span role="status" class="text-sm font-semibold text-shop-accent">
                {{
                    form.recentlySuccessful
                        ? product
                            ? 'Product saved.'
                            : 'Product created.'
                        : visibility.recentlySuccessful
                          ? product?.is_active
                              ? 'Product visible in shop.'
                              : 'Product hidden.'
                          : ''
                }}
            </span>
        </div>
        <AdminFieldError v-if="product" :id="id + '-visibility-update-error'" :message="visibility.errors.is_active" />
    </form>
</template>
