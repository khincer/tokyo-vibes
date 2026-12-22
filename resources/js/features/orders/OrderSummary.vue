<script setup lang="ts">
import { formatMoney } from '../../lib/format-money';
import type { OrderLine } from './order.types';

defineProps<{ items: OrderLine[]; totalCents: number; currency: string }>();

function variantLabel(name: string) {
    return ['S', 'M', 'L', 'XL'].includes(name) ? `Size ${name}` : name;
}
</script>

<template>
    <section aria-labelledby="order-summary" class="rounded-2xl border border-shop-line bg-shop-surface p-5 sm:p-6">
        <h2 id="order-summary" class="text-xl font-semibold tracking-tight">Order summary</h2>
        <ul class="mt-2 divide-y divide-shop-line">
            <li v-for="(item, index) in items" :key="index" class="flex items-center gap-3 py-3">
                <img
                    v-if="item.image_url"
                    :src="item.image_url"
                    alt=""
                    width="48"
                    height="48"
                    class="size-12 shrink-0 rounded-lg border border-shop-line object-cover"
                />
                <div
                    v-else
                    aria-hidden="true"
                    class="size-12 shrink-0 rounded-lg border border-shop-line bg-shop-tint"
                />
                <div class="min-w-0 flex-1">
                    <p class="font-semibold wrap-break-word">{{ item.product_name }}</p>
                    <p class="text-sm wrap-break-word text-shop-muted tabular-nums">
                        <template v-if="item.variant_name">{{ variantLabel(item.variant_name) }} · </template>Qty
                        {{ item.quantity }}
                    </p>
                </div>
                <p class="font-semibold tabular-nums">{{ formatMoney(item.line_total_cents, currency) }}</p>
            </li>
        </ul>
        <dl class="mt-1 flex flex-wrap items-baseline justify-between gap-x-4 border-t border-shop-line pt-4">
            <dt class="font-semibold">Total</dt>
            <dd class="text-xl font-semibold text-shop-accent tabular-nums">{{ formatMoney(totalCents, currency) }}</dd>
        </dl>
    </section>
</template>
