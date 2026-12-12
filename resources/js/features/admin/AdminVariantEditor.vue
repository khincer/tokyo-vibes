<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { useId } from 'vue';
import AdminFieldError from './AdminFieldError.vue';
import type { AdminVariant } from './admin.types';
import { checkboxClass, fieldClass, inputClass, primaryButton, secondaryButton } from './admin.ui';

const props = defineProps<{ productId: number; variant?: AdminVariant }>();
const id = useId();
const form = useForm({
    name: props.variant?.name ?? '',
    sort_order: props.variant?.sort_order ?? 0,
    is_active: props.variant?.is_active ?? true,
});

function save() {
    const url = '/admin/products/' + props.productId + '/variants';
    if (props.variant) {
        form.patch(url + '/' + props.variant.id, { preserveScroll: true });
    } else {
        form.post(url, { preserveScroll: true, onSuccess: () => form.reset() });
    }
}
</script>

<template>
    <form class="grid gap-2" @submit.prevent="save">
        <div class="flex flex-wrap items-start gap-x-4 gap-y-2">
            <div :class="[fieldClass, 'w-full sm:max-w-56']">
                <label :for="id + '-variant-name'" class="text-sm font-semibold">Variant name</label>
                <input
                    :id="id + '-variant-name'"
                    v-model="form.name"
                    :class="inputClass"
                    name="name"
                    required
                    maxlength="120"
                    :aria-invalid="Boolean(form.errors.name)"
                    :aria-describedby="form.errors.name ? id + '-name-error' : undefined"
                />
                <AdminFieldError :id="id + '-name-error'" :message="form.errors.name" />
            </div>
            <div :class="[fieldClass, 'w-24']">
                <label :for="id + '-sort-order'" class="text-sm font-semibold">Sort order</label>
                <input
                    :id="id + '-sort-order'"
                    v-model.number="form.sort_order"
                    :class="inputClass"
                    name="sort_order"
                    type="number"
                    inputmode="numeric"
                    step="1"
                    min="0"
                    max="10000"
                    required
                    :aria-invalid="Boolean(form.errors.sort_order)"
                    :aria-describedby="form.errors.sort_order ? id + '-sort-error' : undefined"
                />
                <AdminFieldError :id="id + '-sort-error'" :message="form.errors.sort_order" />
            </div>
            <label class="mt-6 inline-flex min-h-11 items-center gap-2 text-sm font-semibold">
                <input
                    v-model="form.is_active"
                    :class="checkboxClass"
                    name="is_active"
                    type="checkbox"
                    :aria-invalid="Boolean(form.errors.is_active)"
                    :aria-describedby="form.errors.is_active ? id + '-active-error' : undefined"
                />
                Active
            </label>
            <button
                type="submit"
                :class="[variant ? secondaryButton : primaryButton, 'mt-6']"
                :disabled="form.processing"
            >
                {{ form.processing ? 'Saving…' : variant ? 'Save variant' : 'Add variant' }}
            </button>
        </div>
        <AdminFieldError :id="id + '-active-error'" :message="form.errors.is_active" />
        <p role="status" class="text-sm font-semibold text-shop-accent">
            {{ form.recentlySuccessful ? (variant ? 'Variant saved.' : 'Variant added.') : '' }}
        </p>
    </form>
</template>
