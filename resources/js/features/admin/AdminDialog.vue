<script setup lang="ts">
import { onMounted, ref, useId, watch } from 'vue';
import { secondaryButton } from './admin.ui';

defineProps<{ title: string }>();
const open = defineModel<boolean>('open', { required: true });
const dialog = ref<HTMLDialogElement | null>(null);
const titleId = useId();

function syncDialog() {
    if (!dialog.value) return;
    if (open.value && !dialog.value.open) dialog.value.showModal();
    if (!open.value && dialog.value.open) dialog.value.close();
}

watch(open, syncDialog, { flush: 'post' });
onMounted(syncDialog);
</script>

<template>
    <dialog
        ref="dialog"
        :aria-labelledby="titleId"
        class="fixed inset-0 m-auto max-h-[90dvh] w-[calc(100%-2rem)] max-w-2xl overflow-y-auto scroll-pt-20 scroll-pb-24 overscroll-contain rounded-2xl border border-shop-line bg-shop-surface text-shop-ink backdrop:bg-shop-ink/55"
        @close="open = false"
    >
        <div
            class="sticky top-0 z-10 flex items-center justify-between gap-3 border-b border-shop-line bg-shop-surface px-4 py-3 sm:px-6"
        >
            <h2 :id="titleId" class="text-xl font-semibold wrap-break-word">{{ title }}</h2>
            <button type="button" :class="secondaryButton" @click="open = false">Close</button>
        </div>
        <div v-if="open" class="grid gap-6 p-4 sm:p-6">
            <slot />
        </div>
    </dialog>
</template>
