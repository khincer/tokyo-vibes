<script setup lang="ts">
import { Head, Link, router, useForm } from '@inertiajs/vue3';
import { computed, nextTick, ref } from 'vue';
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
const moving = ref(false);
const failure = ref('');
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

const rows = computed(() =>
    ordered.value.map((slide) => {
        const item = slideTarget(slide);
        const kind = slide.product_id !== null ? 'Product' : 'Collection';
        const status = !item ? 'attention' : slide.is_active && item.is_active ? 'showing' : 'hidden';
        const name = item ? item.name + (item.is_active ? '' : ' (hidden)') : 'no longer available';
        return { slide, status, target: kind + ': ' + name, image: item?.image_path } as const;
    }),
);
const nothingShowing = computed(() => rows.value.length > 0 && rows.value.every((row) => row.status !== 'showing'));
const badges = {
    showing: { label: 'Showing', style: 'bg-green-100 text-green-800' },
    hidden: { label: 'Hidden', style: 'bg-shop-canvas text-shop-muted' },
    attention: { label: 'Needs attention', style: 'bg-amber-100 text-amber-900' },
};

function move(slide: AdminSlide, direction: 'up' | 'down') {
    if (moving.value) return;
    moving.value = true;
    notice.value = '';
    failure.value = '';
    const fail = () => {
        failure.value = slide.title + ' could not be moved. The list was reloaded.';
        router.reload();
        return false;
    };
    router.patch(
        '/admin/offer/slides/' + slide.id + '/position',
        { direction },
        {
            preserveScroll: true,
            onSuccess: async () => {
                const position = ordered.value.findIndex((item) => item.id === slide.id) + 1;
                notice.value = slide.title + ' moved to position ' + position + ' of ' + ordered.value.length + '.';
                moving.value = false;
                await nextTick();
                const [same, other] = (direction === 'up' ? ['up', 'down'] : ['down', 'up']).map(
                    (way) => document.getElementById('move-' + way + '-' + slide.id) as HTMLButtonElement | null,
                );
                (same?.disabled ? other : same)?.focus();
            },
            onHttpException: fail,
            onNetworkError: fail,
            onFinish: () => {
                moving.value = false;
            },
        },
    );
}

function edit(slide?: AdminSlide) {
    failure.value = '';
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
                <p class="mt-2 text-shop-muted">Slides show in this order at the top of the Offer page.</p>
            </div>
            <div class="flex flex-wrap items-center gap-3">
                <Link href="/" :class="textLink">Preview storefront</Link>
                <button v-if="hasTargets" type="button" :class="primaryButton" @click="edit()">Add slide</button>
            </div>
        </div>

        <p role="status" class="mt-3 min-h-6 font-semibold text-shop-accent">{{ notice }}</p>
        <p
            v-if="failure"
            role="alert"
            class="mb-3 rounded-lg border border-shop-error bg-shop-error-bg px-4 py-3 text-shop-error"
        >
            {{ failure }}
        </p>
        <p v-if="nothingShowing" class="mb-3 rounded-lg bg-amber-100 px-4 py-3 text-amber-900">
            <strong>No slides are showing on the storefront.</strong>
            A slide shows when it is turned on and its product or collection is visible.
        </p>
        <div :class="panelClass">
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
            <ol v-if="slides.length" aria-label="Slides" class="divide-y divide-shop-line">
                <li
                    v-for="(row, index) in rows"
                    :key="row.slide.id"
                    class="grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-4 gap-y-3 p-4 sm:grid-cols-[auto_11rem_minmax(0,1fr)_auto] sm:px-6"
                >
                    <div class="row-span-3 grid justify-items-center gap-1 self-start sm:row-span-1 sm:self-center">
                        <button
                            :id="'move-up-' + row.slide.id"
                            type="button"
                            :class="[secondaryButton, 'min-w-11 disabled:cursor-default disabled:opacity-40']"
                            :aria-label="'Move up: ' + row.slide.title"
                            :disabled="moving || index === 0"
                            @click="move(row.slide, 'up')"
                        >
                            <span aria-hidden="true">↑</span>
                        </button>
                        <span class="font-semibold tabular-nums">{{ index + 1 }}</span>
                        <button
                            :id="'move-down-' + row.slide.id"
                            type="button"
                            :class="[secondaryButton, 'min-w-11 disabled:cursor-default disabled:opacity-40']"
                            :aria-label="'Move down: ' + row.slide.title"
                            :disabled="moving || index === rows.length - 1"
                            @click="move(row.slide, 'down')"
                        >
                            <span aria-hidden="true">↓</span>
                        </button>
                    </div>
                    <div class="grid h-24 place-items-center overflow-hidden rounded-lg bg-shop-canvas">
                        <img v-if="row.image" :src="row.image" alt="" loading="lazy" class="size-full object-cover" />
                        <span v-else class="text-sm text-shop-muted">No picture</span>
                    </div>
                    <div class="col-start-2 min-w-0 sm:col-start-auto">
                        <h2 class="font-semibold wrap-anywhere">{{ row.slide.title }}</h2>
                        <p class="text-sm wrap-anywhere text-shop-muted">{{ row.target }}</p>
                        <p v-if="row.status === 'attention'" class="mt-1 text-sm text-amber-900">
                            Choose another product or collection to show this slide.
                        </p>
                    </div>
                    <div class="col-start-2 flex flex-wrap items-center justify-between gap-3 sm:col-start-auto">
                        <span :class="['rounded-full px-3 py-1 text-xs font-semibold', badges[row.status].style]">{{
                            badges[row.status].label
                        }}</span>
                        <button
                            type="button"
                            :class="secondaryButton"
                            :aria-label="'Edit slide: ' + row.slide.title"
                            @click="edit(row.slide)"
                        >
                            Edit
                        </button>
                    </div>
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
