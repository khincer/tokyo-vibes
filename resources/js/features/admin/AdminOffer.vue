<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AdminDialog from './AdminDialog.vue';
import AdminFieldError from './AdminFieldError.vue';
import AdminShell from './AdminShell.vue';
import type { AdminSlide, AdminSlideTarget } from './admin.types';
import {
    dialogActions,
    checkboxClass,
    dangerButton,
    fieldClass,
    inputClass,
    panelClass,
    primaryButton,
    secondaryButton,
    textLink,
} from './admin.ui';

const props = defineProps<{ slides: AdminSlide[]; products: AdminSlideTarget[]; collections: AdminSlideTarget[] }>();
const editorOpen = ref(false);
const selected = ref<AdminSlide>();
const target = ref('');
const notice = ref('');
const form = useForm({
    title: '',
    description: '',
    product_id: null as number | null,
    collection_id: null as number | null,
    sort_order: 0,
    is_active: true,
});
const removal = useForm({});
const ordered = computed(() => [...props.slides].sort((a, b) => a.sort_order - b.sort_order || a.id - b.id));
const hasTargets = computed(() => props.products.length + props.collections.length > 0);
const hasVisibleTargets = computed(
    () => props.products.some((item) => item.is_active) || props.collections.some((item) => item.is_active),
);
const maxPosition = 10_000;
const nextPosition = computed(() => Math.min(maxPosition, (ordered.value.at(-1)?.sort_order ?? 0) + 10));

function slideTarget(slide: AdminSlide) {
    return slide.product_id !== null
        ? props.products.find((item) => item.id === slide.product_id)
        : props.collections.find((item) => item.id === slide.collection_id);
}

function edit(slide?: AdminSlide) {
    selected.value = slide;
    form.title = slide?.title ?? '';
    form.description = slide?.description ?? '';
    form.sort_order = slide?.sort_order ?? nextPosition.value;
    form.is_active = slide?.is_active ?? true;
    target.value = slide?.product_id
        ? 'product:' + slide.product_id
        : slide?.collection_id
          ? 'collection:' + slide.collection_id
          : '';
    form.clearErrors();
    notice.value = '';
    editorOpen.value = true;
}

function save() {
    const [kind, id] = target.value.split(':');
    form.product_id = kind === 'product' ? Number(id) : null;
    form.collection_id = kind === 'collection' ? Number(id) : null;
    const options = {
        preserveScroll: true,
        onSuccess: () => {
            notice.value = selected.value ? 'Slide saved.' : 'Slide added.';
            editorOpen.value = false;
        },
    };
    if (selected.value) form.patch('/admin/offer/slides/' + selected.value.id, options);
    else form.post('/admin/offer/slides', options);
}

function remove() {
    if (!selected.value || !window.confirm('Remove this carousel slide?')) return;
    removal.delete('/admin/offer/slides/' + selected.value.id, {
        preserveScroll: true,
        onSuccess: () => {
            editorOpen.value = false;
            notice.value = 'Slide removed.';
        },
    });
}
</script>

<template>
    <Head title="Offer carousel" />
    <AdminShell current="offer">
        <div class="flex flex-wrap items-start justify-between gap-4">
            <div>
                <h1 class="text-3xl font-semibold tracking-tight sm:text-4xl">Offer carousel</h1>
                <p class="mt-2 text-shop-muted">Feature products or collections at the top of the Offer page.</p>
            </div>
            <div class="flex flex-wrap items-center gap-3">
                <Link href="/" :class="textLink">Preview storefront</Link>
                <button v-if="hasTargets" type="button" :class="primaryButton" @click="edit()">Add slide</button>
            </div>
        </div>

        <p v-if="notice" role="status" class="mt-4 font-semibold text-shop-accent">{{ notice }}</p>
        <div :class="[panelClass, 'mt-6']">
            <p v-if="!hasTargets" class="p-5 text-shop-muted">
                <Link href="/admin/products" :class="textLink">Add a product</Link>
                or <Link href="/admin/collections" :class="textLink">add a collection</Link> before creating a slide.
            </p>
            <p v-else-if="!hasVisibleTargets" class="p-5 text-shop-muted">
                To display a slide, publish its target in
                <Link href="/admin/products" :class="textLink">Products</Link> or
                <Link href="/admin/collections" :class="textLink">Collections</Link>.
            </p>
            <p v-if="hasVisibleTargets && !slides.length" class="p-5 text-shop-muted">
                No slides yet. Add a slide to show the carousel.
            </p>
            <ol v-if="slides.length" class="divide-y divide-shop-line">
                <li
                    v-for="slide in ordered"
                    :key="slide.id"
                    class="flex flex-wrap items-center justify-between gap-3 p-4 sm:px-6"
                >
                    <div class="min-w-0">
                        <h2 class="font-semibold wrap-break-word">{{ slide.title }}</h2>
                        <p class="text-sm text-shop-muted">
                            {{ slide.product_id !== null ? 'Product' : 'Collection' }}:
                            {{ slideTarget(slide)?.name ?? 'Unavailable' }}
                            · Position {{ slide.sort_order }} ·
                            {{ slide.is_active && slideTarget(slide)?.is_active ? 'Visible' : 'Hidden' }}
                        </p>
                    </div>
                    <button
                        type="button"
                        :class="secondaryButton"
                        :aria-label="'Edit slide: ' + slide.title"
                        @click="edit(slide)"
                    >
                        Edit
                    </button>
                </li>
            </ol>
        </div>

        <AdminDialog v-model:open="editorOpen" :title="selected ? 'Edit slide' : 'Add slide'">
            <form class="grid gap-4" @submit.prevent="save">
                <div :class="fieldClass">
                    <label for="slide-title" class="text-sm font-semibold">Slide title</label>
                    <input id="slide-title" v-model="form.title" :class="inputClass" required maxlength="160" />
                    <AdminFieldError id="slide-title-error" :message="form.errors.title" />
                </div>
                <div :class="fieldClass">
                    <label for="slide-description" class="text-sm font-semibold">Caption (optional)</label>
                    <textarea
                        id="slide-description"
                        v-model="form.description"
                        :class="inputClass"
                        rows="3"
                        maxlength="1000"
                    />
                    <AdminFieldError id="slide-description-error" :message="form.errors.description" />
                </div>
                <div :class="fieldClass">
                    <label for="slide-target" class="text-sm font-semibold">Link to</label>
                    <select id="slide-target" v-model="target" :class="inputClass" required>
                        <option value="" disabled>Select a product or collection</option>
                        <optgroup v-if="products.length" label="Products">
                            <option v-for="product in products" :key="product.id" :value="'product:' + product.id">
                                {{ product.name }}{{ product.is_active ? '' : ' (hidden)' }}
                            </option>
                        </optgroup>
                        <optgroup v-if="collections.length" label="Collections">
                            <option
                                v-for="collection in collections"
                                :key="collection.id"
                                :value="'collection:' + collection.id"
                            >
                                {{ collection.name }}{{ collection.is_active ? '' : ' (hidden)' }}
                            </option>
                        </optgroup>
                    </select>
                    <p class="text-sm text-shop-muted">
                        The slide uses the linked item’s image and only shows if that item is visible.
                    </p>
                    <AdminFieldError id="slide-product-error" :message="form.errors.product_id" />
                    <AdminFieldError id="slide-collection-error" :message="form.errors.collection_id" />
                </div>
                <div :class="fieldClass">
                    <label for="slide-order" class="text-sm font-semibold">Position</label>
                    <input
                        id="slide-order"
                        v-model.number="form.sort_order"
                        :class="inputClass"
                        type="number"
                        min="0"
                        :max="maxPosition"
                        required
                    />
                    <p class="text-sm text-shop-muted">Lower numbers appear first.</p>
                    <AdminFieldError id="slide-order-error" :message="form.errors.sort_order" />
                </div>
                <label class="flex min-h-11 items-center gap-2 text-sm font-semibold">
                    <input v-model="form.is_active" type="checkbox" :class="checkboxClass" />
                    Show in carousel
                </label>
                <AdminFieldError id="slide-visibility-error" :message="form.errors.is_active" />
                <div :class="dialogActions">
                    <button type="submit" :class="primaryButton" :disabled="form.processing || removal.processing">
                        {{ form.processing ? 'Saving…' : 'Save slide' }}
                    </button>
                    <button
                        v-if="selected"
                        type="button"
                        :class="dangerButton"
                        :disabled="form.processing || removal.processing"
                        @click="remove"
                    >
                        Remove slide
                    </button>
                </div>
            </form>
        </AdminDialog>
    </AdminShell>
</template>
