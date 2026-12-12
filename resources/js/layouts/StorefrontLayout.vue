<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import BrandMark from '@/components/BrandMark.vue';
import CartDropdown from '../features/cart/CartDropdown.vue';

defineProps<{ current?: 'catalog' | 'product' | 'offer' | 'collections' }>();

const navigation = [
    { name: 'Home', href: '/', key: 'offer' },
    { name: 'Shop', href: '/products', key: 'catalog' },
    { name: 'Collections', href: '/collections', key: 'collections' },
] as const;
</script>

<template>
    <div class="flex min-h-dvh flex-col bg-shop-canvas text-shop-ink">
        <a
            href="#main-content"
            class="sr-only z-10 rounded-lg bg-shop-surface px-4 py-3 focus:not-sr-only focus:absolute focus:top-2 focus:left-2 focus:outline-2 focus:outline-offset-2 focus:outline-shop-accent"
        >
            Skip to content
        </a>
        <header class="border-b border-shop-line bg-shop-surface">
            <div
                class="relative mx-auto flex w-full max-w-7xl flex-wrap items-center justify-between gap-x-4 px-4 py-2 sm:px-8"
            >
                <Link
                    href="/"
                    class="inline-flex min-h-11 items-center gap-2.5 rounded-lg font-bold tracking-tight focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                >
                    <BrandMark />
                    <span translate="no">Tokyo Vibes</span>
                </Link>
                <nav aria-label="Store" class="w-full min-[32rem]:w-auto">
                    <ul class="flex flex-wrap gap-1 sm:gap-2">
                        <li v-for="item in navigation" :key="item.key">
                            <Link
                                :href="item.href"
                                :aria-current="current === item.key ? 'page' : undefined"
                                class="inline-flex min-h-11 items-center gap-1.5 rounded-lg px-2 text-sm font-semibold hover:bg-shop-tint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent aria-[current=page]:bg-shop-tint aria-[current=page]:text-shop-accent sm:px-3"
                            >
                                {{ item.name }}
                            </Link>
                        </li>
                        <li><CartDropdown /></li>
                    </ul>
                </nav>
            </div>
        </header>
        <main
            id="main-content"
            tabindex="-1"
            class="mx-auto w-full max-w-7xl flex-1 px-4 outline-none sm:px-8"
            :class="current === 'offer' ? 'pt-3 pb-6 sm:pt-4 sm:pb-8' : 'pt-6 pb-12 sm:pt-10 sm:pb-16'"
        >
            <slot />
        </main>
        <footer class="border-t border-shop-line bg-shop-surface">
            <div
                class="mx-auto w-full max-w-7xl px-4 py-5 text-sm font-semibold text-shop-muted sm:px-8"
                translate="no"
            >
                Tokyo Vibes
            </div>
        </footer>
    </div>
</template>
