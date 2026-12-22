<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { catalogUrl } from './catalog-url';
import { categories } from './categories';

defineProps<{ stocked: string[] }>();
</script>

<template>
    <ul class="grid grid-cols-2 gap-2 md:grid-cols-4">
        <li v-for="category in categories" :key="category.value" class="min-w-0">
            <component
                :is="stocked.includes(category.value) ? Link : 'div'"
                :href="stocked.includes(category.value) ? catalogUrl({ category: category.value }) : undefined"
                class="flex h-full min-h-16 items-center gap-3 rounded-xl border px-3 py-2"
                :class="
                    stocked.includes(category.value)
                        ? 'border-shop-line bg-shop-surface transition-colors duration-180 hover:border-shop-control focus-visible:border-shop-control focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent'
                        : 'border-dashed border-shop-control text-shop-muted'
                "
            >
                <svg
                    aria-hidden="true"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.5"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    class="size-8 shrink-0"
                    :class="{ 'text-shop-accent': stocked.includes(category.value) }"
                >
                    <path :d="category.icon" />
                </svg>
                <span class="min-w-0">
                    <span class="block text-sm font-semibold">{{ category.label }}</span>
                    <span class="block text-xs text-shop-muted">
                        {{ stocked.includes(category.value) ? 'Shop now' : 'Coming soon' }}
                    </span>
                </span>
            </component>
        </li>
    </ul>
</template>
