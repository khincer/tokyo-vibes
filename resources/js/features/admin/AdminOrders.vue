<script setup lang="ts">
import { shortReference } from '../../lib/short-reference';
import { Head, Link, router } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';
import { formatMoney } from '../../lib/format-money';
import AdminOrderStatus from './AdminOrderStatus.vue';
import AdminShell from './AdminShell.vue';
import { orderStatusLabels, type AdminOrdersProps, type OrderStatus, type OrderSummary } from './admin.types';
import { formatOrderDate, inputClass, isoOrderDate, panelClass, secondaryButton, textLink } from './admin.ui';

const props = defineProps<AdminOrdersProps>();

const search = ref('');
watch(
    () => props.filters.search,
    (value) => (search.value = value),
    { immediate: true },
);

const tabs = computed(() => [
    { status: '', label: 'All', count: Object.values(props.counts).reduce((sum, count) => sum + count, 0) },
    ...Object.entries(orderStatusLabels).map(([status, label]) => ({
        status,
        label,
        count: props.counts[status as OrderStatus],
    })),
]);
const isFiltered = computed(() => Boolean(props.filters.status || props.filters.search));
const orderLink =
    'rounded-lg font-semibold underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent';

function query(status: string, term: string, page = 1) {
    return { status: status || undefined, search: term || undefined, page: page > 1 ? page : undefined };
}

function submitSearch() {
    router.get('/admin/orders', query(props.filters.status, search.value.trim()));
}

function openRow(order: OrderSummary, event: MouseEvent) {
    if (!(event.target as HTMLElement).closest('a')) router.visit('/admin/orders/' + order.id);
}
</script>

<template>
    <Head title="Orders" />
    <AdminShell current="orders">
        <h1 class="text-3xl font-semibold tracking-tight sm:text-4xl">Orders</h1>
        <p class="mt-2 mb-5 text-shop-muted">Every order, newest first.</p>

        <div :class="panelClass">
            <div class="flex flex-col gap-3 border-b border-shop-line p-3 xl:flex-row xl:items-center">
                <nav aria-label="Order status">
                    <ul class="flex flex-wrap gap-1">
                        <li v-for="tab in tabs" :key="tab.status">
                            <Link
                                href="/admin/orders"
                                :data="query(tab.status, filters.search)"
                                :aria-current="filters.status === tab.status ? 'page' : undefined"
                                class="inline-flex min-h-11 items-center gap-1.5 rounded-full px-3 text-sm font-semibold hover:bg-shop-tint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent aria-[current]:bg-shop-ink aria-[current]:text-white"
                            >
                                {{ tab.label }} <span class="font-normal tabular-nums">{{ tab.count }}</span>
                            </Link>
                        </li>
                    </ul>
                </nav>
                <form role="search" class="max-xl:order-first xl:ml-auto xl:w-72" @submit.prevent="submitSearch">
                    <input
                        v-model="search"
                        type="search"
                        maxlength="100"
                        enterkeyhint="search"
                        aria-label="Search orders"
                        placeholder="Search order number or customer"
                        :class="inputClass"
                    />
                </form>
            </div>

            <div v-if="!orders.length" class="flex flex-wrap items-center gap-x-4 px-4 py-6 sm:px-6">
                <p class="text-shop-muted">{{ isFiltered ? 'No orders match these filters.' : 'No orders yet.' }}</p>
                <Link v-if="isFiltered" href="/admin/orders" :class="textLink">Clear filters</Link>
            </div>
            <template v-else>
                <table class="hidden w-full text-left md:table">
                    <thead class="border-b border-shop-line text-xs text-shop-muted">
                        <tr>
                            <th scope="col" class="px-4 py-3 font-semibold">Order</th>
                            <th scope="col" class="px-4 py-3 font-semibold">Customer</th>
                            <th scope="col" class="px-4 py-3 font-semibold">Placed</th>
                            <th scope="col" class="px-4 py-3 font-semibold">Status</th>
                            <th scope="col" class="px-4 py-3 text-right font-semibold">Total</th>
                        </tr>
                    </thead>
                    <tbody class="divide-y divide-shop-line">
                        <tr
                            v-for="order in orders"
                            :key="order.id"
                            class="cursor-pointer hover:bg-shop-tint"
                            @click="openRow(order, $event)"
                        >
                            <td class="px-4 py-3">
                                <Link :href="'/admin/orders/' + order.id" :class="[orderLink, 'break-all']">{{
                                    shortReference(order.order_number)
                                }}</Link>
                            </td>
                            <td class="px-4 py-3 wrap-anywhere">{{ order.customer_name }}</td>
                            <td class="px-4 py-3 text-sm text-shop-muted">
                                <time :datetime="isoOrderDate(order.created_at)">{{
                                    formatOrderDate(order.created_at)
                                }}</time>
                            </td>
                            <td class="px-4 py-3"><AdminOrderStatus :status="order.status" /></td>
                            <td class="px-4 py-3 text-right font-semibold whitespace-nowrap tabular-nums">
                                {{ formatMoney(order.total_cents, order.currency) }}
                            </td>
                        </tr>
                    </tbody>
                </table>
                <ul class="divide-y divide-shop-line md:hidden">
                    <li
                        v-for="order in orders"
                        :key="order.id"
                        class="grid cursor-pointer grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-1 px-4 py-3"
                        @click="openRow(order, $event)"
                    >
                        <span class="font-semibold wrap-anywhere">{{ order.customer_name }}</span>
                        <span class="text-right font-semibold tabular-nums">{{
                            formatMoney(order.total_cents, order.currency)
                        }}</span>
                        <Link
                            :href="'/admin/orders/' + order.id"
                            :class="[orderLink, 'py-1 text-sm break-all text-shop-muted']"
                            >{{ order.order_number }}</Link
                        >
                        <span class="text-right"><AdminOrderStatus :status="order.status" /></span>
                        <time :datetime="isoOrderDate(order.created_at)" class="text-sm text-shop-muted">{{
                            formatOrderDate(order.created_at)
                        }}</time>
                    </li>
                </ul>
                <div class="flex flex-wrap items-center justify-between gap-3 border-t border-shop-line px-4 py-3">
                    <p class="text-sm text-shop-muted tabular-nums">
                        {{ pagination.from }}–{{ pagination.to }} of {{ pagination.total }}
                        {{ pagination.total === 1 ? 'order' : 'orders' }}
                    </p>
                    <nav v-if="pagination.last_page > 1" aria-label="Order pages" class="flex gap-2">
                        <Link
                            v-if="pagination.page > 1"
                            href="/admin/orders"
                            :data="query(filters.status, filters.search, pagination.page - 1)"
                            :class="secondaryButton"
                            >Previous</Link
                        >
                        <Link
                            v-if="pagination.page < pagination.last_page"
                            href="/admin/orders"
                            :data="query(filters.status, filters.search, pagination.page + 1)"
                            :class="secondaryButton"
                            >Next</Link
                        >
                    </nav>
                </div>
            </template>
        </div>
    </AdminShell>
</template>
