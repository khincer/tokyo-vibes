<script setup lang="ts">
const quantity = defineModel<number>({ required: true });
defineProps<{ id: string; disabled?: boolean; invalid?: boolean; describedby?: string }>();

const button =
    'inline-grid size-11 cursor-pointer place-items-center text-lg font-semibold hover:bg-shop-tint focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-shop-accent disabled:cursor-default disabled:opacity-40';

function step(change: -1 | 1) {
    quantity.value = Math.min(99, Math.max(1, (Number(quantity.value) || 0) + change));
}
</script>

<template>
    <div class="inline-flex overflow-hidden rounded-lg border border-shop-control bg-shop-surface">
        <button
            type="button"
            :class="button"
            :disabled="disabled || Number(quantity) <= 1"
            aria-label="Decrease quantity"
            @click="step(-1)"
        >
            −
        </button>
        <input
            :id="id"
            v-model.number="quantity"
            type="number"
            name="quantity"
            inputmode="numeric"
            min="1"
            max="99"
            step="1"
            required
            :disabled="disabled"
            :aria-invalid="invalid ? 'true' : undefined"
            :aria-describedby="describedby"
            class="min-h-11 w-14 appearance-textfield border-x border-shop-control bg-shop-surface text-center text-shop-ink tabular-nums focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-shop-accent [&::-webkit-inner-spin-button]:appearance-none"
        />
        <button
            type="button"
            :class="button"
            :disabled="disabled || Number(quantity) >= 99"
            aria-label="Increase quantity"
            @click="step(1)"
        >
            +
        </button>
    </div>
</template>
