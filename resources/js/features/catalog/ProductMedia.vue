<script setup lang="ts">
import { ref } from 'vue';

withDefaults(
    defineProps<{ src: string | null; alt: string; eager?: boolean; wide?: boolean; placeholder?: string }>(),
    {
        placeholder: 'No product photo',
    },
);
const failedSource = ref<string | null>(null);
</script>

<template>
    <div
        class="relative grid w-full place-items-center overflow-hidden bg-shop-tint"
        :class="wide ? 'aspect-[16/10] md:aspect-auto md:min-h-80' : 'aspect-[4/3]'"
    >
        <img
            v-if="src && src !== failedSource"
            :src="src"
            :alt="alt"
            :loading="eager ? 'eager' : 'lazy'"
            :fetchpriority="eager ? 'high' : undefined"
            width="640"
            height="480"
            class="absolute inset-0 size-full"
            :class="wide ? 'object-contain' : 'object-cover'"
            @error="failedSource = src"
        />
        <div v-else class="flex flex-col items-center gap-2 px-3 text-center text-shop-muted">
            <svg
                aria-hidden="true"
                viewBox="0 0 40 40"
                fill="none"
                stroke="currentColor"
                stroke-width="1.5"
                class="size-9"
            >
                <rect x="7" y="9" width="26" height="22" rx="3" />
                <circle cx="15" cy="16" r="2" />
                <path d="m8 27 7-7 4 4 5-6 8 9" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
            <span v-if="placeholder" class="text-sm">{{ placeholder }}</span>
        </div>
    </div>
</template>
