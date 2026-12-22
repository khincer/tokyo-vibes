<script setup lang="ts">
import { formatMoney } from '../../lib/format-money';
import type { CartItem } from '../cart/cart.types';

defineProps<{ items: CartItem[]; currency: string }>();
</script>

<template>
    <ul class="divide-y divide-shop-line">
        <li v-for="item in items" :key="item.item_key" class="flex items-center gap-3 py-2.5">
            <img
                v-if="item.image_url"
                :src="item.image_url"
                alt=""
                width="48"
                height="48"
                class="size-12 shrink-0 rounded-lg border border-shop-line object-cover"
            />
            <div v-else aria-hidden="true" class="size-12 shrink-0 rounded-lg border border-shop-line bg-shop-tint" />
            <div class="min-w-0 flex-1">
                <p class="text-sm font-semibold wrap-break-word">{{ item.product_name }}</p>
                <p class="text-xs text-shop-muted tabular-nums">
                    <template v-if="item.variant_name">{{ item.variant_name }} · </template>Qty {{ item.quantity }}
                </p>
            </div>
            <p class="text-sm font-semibold tabular-nums">{{ formatMoney(item.line_total_cents, currency) }}</p>
        </li>
    </ul>
</template>
