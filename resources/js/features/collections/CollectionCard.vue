<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed, reactive } from 'vue';
import { catalogUrl } from '../catalog/catalog-url';
import type { CollectionWithImages } from './collection.types';

const props = defineProps<{ collection: CollectionWithImages; heading: 'h2' | 'h3' }>();
const failedSources = reactive(new Set<string>());
const images = computed(() => props.collection.background_images.slice(0, 3).filter((src) => !failedSources.has(src)));
</script>

<template>
    <Link
        :href="catalogUrl({ sort: 'recent', collection: collection.slug })"
        class="group relative isolate flex h-full min-h-32 items-end overflow-hidden rounded-xl border border-shop-line bg-shop-tint hover:border-shop-control focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
    >
        <div
            v-if="images.length"
            aria-hidden="true"
            class="absolute inset-0 z-0 grid auto-cols-fr grid-flow-col gap-px"
            :class="images.length === 3 ? 'grid-cols-[2fr_1fr_1fr]' : ''"
        >
            <div v-for="src in images" :key="src" class="relative min-w-0 overflow-hidden">
                <img
                    :src="src"
                    alt=""
                    loading="lazy"
                    width="640"
                    height="480"
                    class="absolute inset-0 size-full object-cover"
                    @error="failedSources.add(src)"
                />
            </div>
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
                class="size-4 shrink-0"
            >
                <path d="M4 10h11m-4-4 4 4-4 4" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
        </div>
    </Link>
</template>
