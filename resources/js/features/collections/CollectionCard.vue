<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, onMounted, reactive, ref } from 'vue';
import { catalogUrl } from '../catalog/catalog-url';
import type { CollectionWithImages } from './collection.types';

const props = defineProps<{ collection: CollectionWithImages; heading: 'h2' | 'h3' }>();
const failedSources = reactive(new Set<string>());
const images = computed(() => props.collection.background_images.filter((src) => !failedSources.has(src)));
const frame = ref(0);
const current = computed(() => frame.value % Math.max(1, images.value.length));
const paused = ref(false);
let timer: number | undefined;

onMounted(() => {
    if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    timer = window.setInterval(() => {
        if (!paused.value) frame.value += 1;
    }, 1000);
});
onBeforeUnmount(() => window.clearInterval(timer));
</script>

<template>
    <Link
        :href="catalogUrl({ sort: 'recent', collection: collection.slug })"
        class="group relative isolate flex h-full min-h-32 items-end overflow-hidden rounded-xl border border-shop-line bg-shop-tint hover:border-shop-control focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
        @mouseenter="paused = true"
        @mouseleave="paused = false"
        @focus="paused = true"
        @blur="paused = false"
    >
        <div v-if="images.length" aria-hidden="true" class="absolute inset-0 z-0">
            <img
                v-for="(src, index) in images"
                :key="src"
                :src="src"
                alt=""
                loading="lazy"
                width="640"
                height="480"
                class="absolute inset-0 size-full object-cover transition-opacity duration-300"
                :class="index === current ? 'opacity-100' : 'opacity-0'"
                @error="failedSources.add(src)"
            />
        </div>
        <div
            class="relative z-10 flex w-full items-end justify-between gap-2 px-3 py-2"
            :class="images.length ? 'bg-black/80 text-white' : 'text-shop-ink'"
        >
            <div class="min-w-0">
                <component
                    :is="heading"
                    class="text-sm font-semibold wrap-break-word underline-offset-2 group-hover:underline"
                >
                    {{ collection.name }}
                </component>
                <p
                    v-if="collection.description"
                    class="mt-0.5 line-clamp-2 text-xs wrap-break-word"
                    :class="images.length ? 'text-white/90' : 'text-shop-muted'"
                >
                    {{ collection.description }}
                </p>
            </div>
            <svg
                aria-hidden="true"
                viewBox="0 0 20 20"
                fill="none"
                stroke="currentColor"
                stroke-width="1.5"
                class="size-4 shrink-0 transition-transform duration-180 motion-safe:group-hover:translate-x-1 motion-safe:group-focus-visible:translate-x-1"
            >
                <path d="M4 10h11m-4-4 4 4-4 4" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
        </div>
    </Link>
</template>
