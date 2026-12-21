<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AdminDialog from './AdminDialog.vue';
import AdminFieldError from './AdminFieldError.vue';
import AdminShell from './AdminShell.vue';
import type { AdminCollection } from './admin.types';
import {
    dialogActions,
    checkboxClass,
    dangerButton,
    fieldClass,
    inputClass,
    panelClass,
    primaryButton,
    secondaryButton,
} from './admin.ui';

const props = defineProps<{ collections: AdminCollection[] }>();

const editorOpen = ref(false);
const selectedId = ref<number>();
const selected = computed(() => props.collections.find((collection) => collection.id === selectedId.value));
const notice = ref('');
const tab = ref<'all' | 'visible' | 'hidden'>('all');
const tabs = computed(() => {
    const visible = props.collections.filter((collection) => collection.is_active).length;
    return [
        { id: 'all', label: 'All', count: props.collections.length },
        { id: 'visible', label: 'Visible', count: visible },
        { id: 'hidden', label: 'Hidden', count: props.collections.length - visible },
    ] as const;
});
const shown = computed(() =>
    tab.value === 'all'
        ? props.collections
        : props.collections.filter((collection) => collection.is_active === (tab.value === 'visible')),
);
const form = useForm({ name: '', description: '', is_active: false, image: null as File | null });
const highlight = useForm({ image: null as File | null });
const removal = useForm({});
const highlightInput = ref<HTMLInputElement | null>(null);
const imageNotice = ref('');
const busy = computed(() => form.processing || highlight.processing || removal.processing);
const imageFormats = 'image/jpeg,image/png,image/webp';

function fileFrom(event: Event) {
    return (event.target as HTMLInputElement).files?.[0] ?? null;
}

function edit(collection?: AdminCollection) {
    selectedId.value = collection?.id;
    form.name = collection?.name ?? '';
    form.description = collection?.description ?? '';
    form.is_active = collection?.is_active ?? false;
    form.image = null;
    form.clearErrors();
    highlight.image = null;
    highlight.clearErrors();
    imageNotice.value = '';
    notice.value = '';
    editorOpen.value = true;
}

function save() {
    const options = {
        preserveScroll: true,
        onSuccess: () => {
            notice.value = selected.value ? 'Collection saved.' : 'Collection created.';
            editorOpen.value = false;
        },
    };
    if (selectedId.value !== undefined) {
        form.transform(({ image: _image, ...metadata }) => metadata).patch(
            '/admin/collections/' + selectedId.value,
            options,
        );
    } else {
        form.transform((data) => data).post('/admin/collections', options);
    }
}

function uploadHighlight() {
    if (!selected.value || !highlight.image || busy.value) return;
    imageNotice.value = '';
    highlight.post('/admin/collections/' + selected.value.id + '/image', {
        preserveScroll: true,
        onSuccess: () => {
            highlight.image = null;
            if (highlightInput.value) highlightInput.value.value = '';
            imageNotice.value = 'Highlight image saved.';
        },
    });
}

function removeHighlight() {
    if (!selected.value || busy.value) return;
    imageNotice.value = '';
    removal.delete('/admin/collections/' + selected.value.id + '/image', {
        preserveScroll: true,
        onSuccess: () => {
            imageNotice.value = 'Highlight removed. Product photos will be used when available.';
        },
    });
}
</script>

<template>
    <Head title="Collections" />
    <AdminShell current="collections">
        <div class="flex flex-wrap items-start justify-between gap-4">
            <div>
                <h1 class="text-3xl font-semibold tracking-tight sm:text-4xl">Collections</h1>
                <p class="mt-2 text-shop-muted">Add products to a collection from the Products page.</p>
            </div>
            <button type="button" :class="primaryButton" @click="edit()">Add collection</button>
        </div>
        <p v-if="notice" role="status" class="mt-4 font-semibold text-shop-accent">{{ notice }}</p>

        <div :class="[panelClass, 'mt-5']">
            <p v-if="!collections.length" class="px-4 py-6 text-shop-muted sm:px-6">
                No collections yet. Create one to group products.
            </p>
            <template v-else>
                <div class="border-b border-shop-line p-3">
                    <ul aria-label="Collection visibility" class="flex flex-wrap gap-1">
                        <li v-for="item in tabs" :key="item.id">
                            <button
                                type="button"
                                :aria-pressed="tab === item.id"
                                class="inline-flex min-h-11 cursor-pointer items-center gap-1.5 rounded-full px-3 text-sm font-semibold hover:bg-shop-tint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent aria-pressed:bg-shop-ink aria-pressed:text-white"
                                @click="tab = item.id"
                            >
                                {{ item.label }} <span class="font-normal tabular-nums">{{ item.count }}</span>
                            </button>
                        </li>
                    </ul>
                </div>
                <p v-if="!shown.length" class="px-4 py-6 text-shop-muted sm:px-6">No {{ tab }} collections.</p>
                <ul v-else aria-label="Collections" class="grid gap-3 p-3 sm:grid-cols-2 lg:grid-cols-3">
                    <li v-for="collection in shown" :key="collection.id" class="min-w-0">
                        <button
                            type="button"
                            :aria-label="'Edit collection: ' + collection.name"
                            :aria-describedby="'collection-summary-' + collection.id"
                            class="group flex h-full w-full cursor-pointer flex-col overflow-hidden rounded-xl border border-shop-line bg-shop-surface text-left hover:border-shop-control focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                            @click="edit(collection)"
                        >
                            <span class="flex h-40 w-full gap-0.5 bg-shop-canvas">
                                <img
                                    v-for="image in collection.background_images"
                                    :key="image"
                                    :src="image"
                                    alt=""
                                    loading="lazy"
                                    class="h-full min-w-0 flex-1 object-cover"
                                />
                                <span v-if="!collection.background_images.length" class="m-auto text-sm text-shop-muted"
                                    >No cover yet</span
                                >
                            </span>
                            <span :id="'collection-summary-' + collection.id" class="grid w-full gap-1 p-3">
                                <span class="flex items-start justify-between gap-2">
                                    <span class="min-w-0 font-semibold wrap-anywhere group-hover:text-shop-accent">{{
                                        collection.name
                                    }}</span>
                                    <span
                                        class="shrink-0 rounded-full px-2.5 py-0.5 text-xs font-semibold"
                                        :class="
                                            collection.is_active
                                                ? 'bg-green-100 text-green-800'
                                                : 'bg-slate-100 text-slate-600'
                                        "
                                        >{{ collection.is_active ? 'Visible' : 'Hidden' }}</span
                                    >
                                </span>
                                <span class="text-sm text-shop-muted tabular-nums">
                                    {{ collection.product_count }}
                                    {{ collection.product_count === 1 ? 'product' : 'products' }}
                                </span>
                            </span>
                        </button>
                    </li>
                </ul>
            </template>
        </div>

        <AdminDialog v-model:open="editorOpen" :title="selected ? 'Edit collection' : 'Add collection'">
            <form class="grid gap-4" @submit.prevent="save">
                <div :class="fieldClass">
                    <label for="collection-name" class="text-sm font-semibold">Collection name</label>
                    <input id="collection-name" v-model="form.name" :class="inputClass" required maxlength="160" />
                    <AdminFieldError id="collection-name-error" :message="form.errors.name" />
                </div>
                <div :class="fieldClass">
                    <label for="collection-description" class="text-sm font-semibold">Description (optional)</label>
                    <textarea
                        id="collection-description"
                        v-model="form.description"
                        :class="inputClass"
                        rows="3"
                        maxlength="4000"
                    />
                    <AdminFieldError id="collection-description-error" :message="form.errors.description" />
                </div>
                <label class="flex min-h-11 items-center gap-2 text-sm font-semibold">
                    <input v-model="form.is_active" type="checkbox" :class="checkboxClass" />
                    {{ selected ? 'Show in the shop' : 'Publish in shop' }}
                </label>
                <AdminFieldError id="collection-visibility-error" :message="form.errors.is_active" />
                <div v-if="!selected" :class="fieldClass">
                    <label for="create-highlight" class="text-sm font-semibold">Highlight image (optional)</label>
                    <input
                        id="create-highlight"
                        type="file"
                        :accept="imageFormats"
                        :class="inputClass"
                        :aria-invalid="Boolean(form.errors.image)"
                        :aria-describedby="
                            form.errors.image ? 'create-highlight-hint create-highlight-error' : 'create-highlight-hint'
                        "
                        @change="form.image = fileFrom($event)"
                    />
                    <p id="create-highlight-hint" class="text-sm text-shop-muted">
                        JPEG, PNG, or WebP, up to 2 MB. Without a highlight, the homepage uses photos from this
                        collection’s products.
                    </p>
                    <AdminFieldError id="create-highlight-error" :message="form.errors.image" />
                </div>
                <div :class="dialogActions">
                    <button type="submit" :class="primaryButton" :disabled="busy">
                        {{
                            form.processing
                                ? 'Saving…'
                                : selected
                                  ? 'Save collection'
                                  : form.is_active
                                    ? 'Publish collection'
                                    : 'Save as draft'
                        }}
                    </button>
                </div>
            </form>
            <section
                v-if="selected"
                aria-labelledby="highlight-heading"
                class="grid gap-3 border-t border-shop-line pt-4"
            >
                <h3 id="highlight-heading" class="font-semibold">Highlight image</h3>
                <img
                    v-if="selected.highlight_image_url"
                    :src="selected.highlight_image_url"
                    alt="Current highlight image"
                    width="256"
                    height="144"
                    class="aspect-video w-full max-w-64 rounded-lg bg-shop-tint object-cover"
                />
                <form class="grid gap-2" @submit.prevent="uploadHighlight">
                    <label for="edit-highlight" class="text-sm font-semibold">
                        {{ selected.highlight_image_url ? 'Replacement image' : 'Upload a highlight image' }}
                    </label>
                    <input
                        id="edit-highlight"
                        ref="highlightInput"
                        type="file"
                        :accept="imageFormats"
                        :class="inputClass"
                        :aria-invalid="Boolean(highlight.errors.image)"
                        :aria-describedby="
                            highlight.errors.image ? 'edit-highlight-hint edit-highlight-error' : 'edit-highlight-hint'
                        "
                        @change="highlight.image = fileFrom($event)"
                    />
                    <p id="edit-highlight-hint" class="text-sm text-shop-muted">
                        JPEG, PNG, or WebP, up to 2 MB. Without a highlight, the homepage uses photos from this
                        collection’s products.
                    </p>
                    <AdminFieldError id="edit-highlight-error" :message="highlight.errors.image" />
                    <div class="flex flex-wrap gap-2">
                        <button type="submit" :class="secondaryButton" :disabled="busy || !highlight.image">
                            {{ highlight.processing ? 'Uploading…' : 'Upload image' }}
                        </button>
                        <button
                            v-if="selected.highlight_image_url"
                            type="button"
                            :class="dangerButton"
                            :disabled="busy"
                            @click="removeHighlight"
                        >
                            {{ removal.processing ? 'Removing…' : 'Remove highlight' }}
                        </button>
                    </div>
                    <p v-if="imageNotice" role="status" class="text-sm text-shop-accent">{{ imageNotice }}</p>
                </form>
            </section>
        </AdminDialog>
    </AdminShell>
</template>
