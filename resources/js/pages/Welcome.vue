<script setup lang="ts">
import { Head } from '@inertiajs/vue3';

defineProps<{ name: string }>();
</script>

<template>
    <Head :title="name" />
    <main>
        <h1>{{ name }}</h1>
        <p>The storefront is not open yet.</p>
    </main>
</template>
