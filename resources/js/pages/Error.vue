<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';

defineProps<{ status: number }>();
</script>

<template>
    <Head title="Request failed" />
    <main>
        <h1>Request failed ({{ status }})</h1>
        <Link href="/">Return to the storefront</Link>
    </main>
</template>
