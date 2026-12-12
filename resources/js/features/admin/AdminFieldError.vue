<script setup lang="ts">
defineProps<{ id: string; message?: string | string[] }>();
</script>

<template>
    <p v-if="message" :id="id" role="alert" class="text-sm text-shop-error">
        {{ Array.isArray(message) ? message.join(' ') : message }}
    </p>
</template>
