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
                <p class="mt-2 text-shop-muted">
                    Group related products. Add products to a collection from the Products page.
                </p>
            </div>
            <button type="button" :class="primaryButton" @click="edit()">Add collection</button>
        </div>
        <p v-if="notice" role="status" class="mt-4 font-semibold text-shop-accent">{{ notice }}</p>

        <div :class="[panelClass, 'mt-6']">
            <p v-if="!collections.length" class="p-5 text-shop-muted">
                No collections yet. Create one to group products.
            </p>
            <ul v-else class="divide-y divide-shop-line">
                <li
                    v-for="collection in collections"
                    :key="collection.id"
                    class="flex flex-wrap items-center justify-between gap-3 p-4 sm:px-6"
                >
                    <div class="min-w-0">
                        <h2 class="font-semibold wrap-break-word">{{ collection.name }}</h2>
                        <p class="text-sm text-shop-muted">{{ collection.is_active ? 'Visible' : 'Hidden' }}</p>
                    </div>
                    <button
                        type="button"
                        :class="secondaryButton"
                        :aria-label="'Edit collection: ' + collection.name"
                        @click="edit(collection)"
                    >
                        Edit
                    </button>
                </li>
            </ul>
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
