<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import ProductMedia from '../catalog/ProductMedia.vue';
import type { OfferSlide } from './offer.types';

const props = defineProps<{ slides: OfferSlide[] }>();

const selected = ref(0);
const position = computed(() => Math.min(selected.value, Math.max(0, props.slides.length - 1)));
const slide = computed(() => props.slides[position.value]);
// Collection artwork wipes in once, when the banner first appears; later slides swap in place.
const entry = ref<'hidden' | 'wiping' | 'done'>(props.slides[0]?.href.startsWith('/products?') ? 'hidden' : 'done');
const control =
    'inline-grid size-11 cursor-pointer place-items-center rounded-lg border border-shop-control bg-shop-surface hover:bg-shop-tint active:bg-shop-line focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent';

function step(direction: -1 | 1) {
    const count = props.slides.length;
    if (count < 2) return;
    entry.value = 'done';
    selected.value = (position.value + direction + count) % count;
}
</script>

<template>
    <section
        v-if="slide"
        aria-label="Featured products and collections"
        aria-roledescription="carousel"
        class="grid min-w-0 grid-rows-[1fr_auto] overflow-hidden rounded-xl border border-shop-line bg-shop-tint"
    >
        <div
            aria-live="polite"
            aria-atomic="true"
            class="grid min-h-44"
            :class="slide.image_path ? 'min-[30rem]:grid-cols-[minmax(0,1fr)_minmax(0,0.9fr)]' : ''"
        >
            <div
                :key="slide.id"
                role="group"
                aria-roledescription="slide"
                :aria-label="`${position + 1} of ${slides.length}`"
                class="grid min-w-0 content-center justify-items-start gap-2 p-4 sm:gap-3 sm:p-5"
            >
                <h2 class="text-2xl leading-tight font-semibold tracking-tight wrap-break-word sm:text-3xl">
                    {{ slide.title }}
                </h2>
                <p v-if="slide.description" class="max-w-prose text-sm wrap-break-word text-shop-muted">
                    {{ slide.description }}
                </p>
                <Link
                    :href="slide.href"
                    class="inline-flex min-h-11 items-center rounded-md bg-shop-accent px-3 text-sm font-semibold text-white hover:bg-shop-accent-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                >
                    {{ slide.href.startsWith('/products/') ? 'View product' : 'Shop collection' }}
                </Link>
            </div>
            <div
                v-if="slide.image_path"
                class="min-[30rem]:min-h-36 relative min-h-32 min-w-0"
                :class="{
                    'motion-safe:[clip-path:inset(0_100%_0_0)]': entry === 'hidden',
                    'motion-safe:animate-wipe': entry === 'wiping',
                }"
                @load.capture="entry = entry === 'hidden' ? 'wiping' : entry"
                @error.capture="entry = 'done'"
                @animationend="entry = 'done'"
            >
                <ProductMedia
                    :src="slide.image_path"
                    alt=""
                    placeholder=""
                    eager
                    wide
                    class="absolute! inset-0 h-full aspect-auto! md:min-h-0!"
                />
            </div>
        </div>
        <div
            v-if="slides.length > 1"
            class="flex flex-wrap items-center justify-between gap-2 border-t border-shop-line bg-shop-surface px-3 py-1.5"
        >
            <p class="text-xs text-shop-muted tabular-nums">Slide {{ position + 1 }} of {{ slides.length }}</p>
            <div class="flex items-center gap-2">
                <button type="button" :class="control" aria-label="Previous slide" @click="step(-1)">
                    <svg aria-hidden="true" viewBox="0 0 20 20" fill="none" stroke="currentColor" class="size-5">
                        <path
                            d="M15 10H5m4-4-4 4 4 4"
                            stroke-width="1.5"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                        />
                    </svg>
                </button>
                <button type="button" :class="control" aria-label="Next slide" @click="step(1)">
                    <svg aria-hidden="true" viewBox="0 0 20 20" fill="none" stroke="currentColor" class="size-5">
                        <path
                            d="M5 10h10m-4-4 4 4-4 4"
                            stroke-width="1.5"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                        />
                    </svg>
                </button>
            </div>
        </div>
    </section>
</template>
