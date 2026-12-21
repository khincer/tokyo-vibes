<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import { ref } from 'vue';
import { secondaryButton } from './admin.ui';
import BrandMark from '@/components/BrandMark.vue';

defineProps<{ current?: 'dashboard' | 'orders' | 'order' | 'products' | 'collections' | 'offer' }>();

const expanded = ref(false);
const menuButton = ref<HTMLButtonElement>();

function closeMenu() {
    if (!expanded.value) return;
    expanded.value = false;
    menuButton.value?.focus();
}

const sections = [
    { id: 'dashboard', href: '/admin', name: 'Dashboard' },
    { id: 'orders', href: '/admin/orders', name: 'Orders' },
    { id: 'products', href: '/admin/products', name: 'Products' },
    { id: 'collections', href: '/admin/collections', name: 'Collections' },
    { id: 'offer', href: '/admin/offer', name: 'Offer' },
] as const;
</script>

<template>
    <div class="flex min-h-dvh flex-col bg-shop-canvas text-shop-ink">
        <a
            href="#admin-main"
            class="sr-only z-10 rounded-lg bg-shop-surface px-4 py-3 focus:not-sr-only focus:absolute focus:top-2 focus:left-2 focus:outline-2 focus:outline-offset-2 focus:outline-shop-accent"
        >
            Skip to content
        </a>
        <header @keydown.esc="closeMenu" class="border-b border-shop-line bg-shop-surface">
            <div
                class="mx-auto flex w-full max-w-7xl flex-wrap items-center justify-between gap-x-6 gap-y-1 px-4 py-2 sm:px-8"
            >
                <Link
                    :href="current ? '/admin' : '/'"
                    class="inline-flex min-h-11 flex-wrap items-center gap-x-2 rounded-lg font-bold tracking-tight focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                >
                    <BrandMark />
                    <span translate="no">Tokyo Vibes</span>
                    <span class="text-sm font-semibold text-shop-muted">Admin</span>
                </Link>
                <button
                    v-if="current"
                    ref="menuButton"
                    type="button"
                    aria-controls="admin-nav"
                    :aria-expanded="expanded"
                    :class="[secondaryButton, 'lg:hidden']"
                    @click="expanded = !expanded"
                >
                    Menu
                </button>
                <nav
                    v-if="current"
                    id="admin-nav"
                    aria-label="Admin"
                    :class="['w-full lg:block lg:w-auto', { hidden: !expanded }]"
                >
                    <ul class="flex flex-wrap items-center gap-x-1 gap-y-1">
                        <li v-for="section in sections" :key="section.id">
                            <Link
                                :href="section.href"
                                @click="expanded = false"
                                :aria-current="
                                    current === section.id
                                        ? 'page'
                                        : current === 'order' && section.id === 'orders'
                                          ? 'location'
                                          : undefined
                                "
                                class="inline-flex min-h-11 items-center rounded-lg px-3 text-sm font-semibold hover:bg-shop-tint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent aria-[current]:bg-shop-tint aria-[current]:text-shop-accent"
                            >
                                {{ section.name }}
                            </Link>
                        </li>
                        <li>
                            <Form action="/admin/logout" method="post" #default="{ processing }">
                                <button
                                    type="submit"
                                    :disabled="processing"
                                    class="min-h-11 cursor-pointer rounded-lg px-3 text-sm font-semibold text-shop-muted hover:bg-shop-tint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent disabled:cursor-wait"
                                >
                                    {{ processing ? 'Signing out…' : 'Sign out' }}
                                </button>
                            </Form>
                        </li>
                    </ul>
                </nav>
            </div>
        </header>
        <main
            id="admin-main"
            tabindex="-1"
            class="mx-auto w-full max-w-7xl flex-1 px-4 pt-6 pb-12 outline-none sm:px-8 sm:pt-10 sm:pb-16"
        >
            <slot />
        </main>
    </div>
</template>
