<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { ref, useId } from 'vue';
import AdminFieldError from './AdminFieldError.vue';
import type { AdminProduct } from './admin.types';
import { dangerButton, primaryButton } from './admin.ui';

const props = defineProps<{ product: AdminProduct }>();
const id = useId();
const input = ref<HTMLInputElement | null>(null);
const upload = useForm<{ image: File | null }>({ image: null });
const remove = useForm({});

function pickImage(event: Event) {
    upload.image = (event.target as HTMLInputElement).files?.[0] ?? null;
}

function save() {
    if (
        !upload.image ||
        (props.product.image_path && !window.confirm('Replace this product image? The previous image will be removed.'))
    )
        return;
    upload.post('/admin/products/' + props.product.id + '/image', {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            upload.reset();
            if (input.value) input.value.value = '';
        },
    });
}

function deleteImage() {
    if (!window.confirm('Remove this product image? This cannot be undone.')) return;
    remove.delete('/admin/products/' + props.product.id + '/image', { preserveScroll: true });
}
</script>

<template>
    <div class="grid gap-3">
        <div
            v-if="product.image_path"
            class="h-24 w-24 overflow-hidden rounded-lg border border-shop-line bg-shop-canvas"
        >
            <img
                :src="product.image_path"
                :alt="product.name"
                class="size-full object-cover"
                width="96"
                height="96"
                loading="lazy"
            />
        </div>
        <form class="grid gap-2" @submit.prevent="save">
            <label :for="id + '-image'" class="text-sm font-semibold">{{
                product.image_path ? 'Replacement image' : 'Product image'
            }}</label>
            <input
                :id="id + '-image'"
                ref="input"
                type="file"
                name="image"
                accept="image/jpeg,image/png,image/webp"
                required
                :aria-invalid="Boolean(upload.errors.image)"
                :aria-describedby="id + '-hint' + (upload.errors.image ? ' ' + id + '-error' : '')"
                class="min-h-11 w-full rounded-lg border border-shop-control px-2 py-1.5 text-sm file:mr-2 file:cursor-pointer file:rounded-md file:border-none file:bg-shop-tint file:px-2 file:py-1.5 file:font-semibold file:text-shop-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent sm:max-w-md"
                @change="pickImage"
            />
            <p :id="id + '-hint'" class="text-sm text-shop-muted">JPEG, PNG, or WebP, up to 2 MB.</p>
            <AdminFieldError :id="id + '-error'" :message="upload.errors.image" />
            <div class="flex flex-wrap items-center gap-2">
                <button type="submit" :class="primaryButton" :disabled="upload.processing || remove.processing">
                    {{ upload.processing ? 'Uploading…' : 'Upload image' }}
                </button>
                <button
                    v-if="product.image_path"
                    type="button"
                    :class="dangerButton"
                    :disabled="upload.processing || remove.processing"
                    @click="deleteImage"
                >
                    {{ remove.processing ? 'Removing…' : 'Remove image' }}
                </button>
                <span role="status" class="text-sm font-semibold text-shop-accent">
                    {{
                        upload.recentlySuccessful
                            ? 'Image uploaded.'
                            : remove.recentlySuccessful
                              ? 'Image removed.'
                              : ''
                    }}
                </span>
            </div>
        </form>
    </div>
</template>
