<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed, nextTick, onBeforeUnmount, onMounted, ref, useId, watch } from 'vue';
import { overlayHeaders } from '../cart/cart-overlay';
import { formatMoney } from '../../lib/format-money';
import CheckoutItems from './CheckoutItems.vue';
import { checkoutDraft, clearCheckoutDraft } from './checkout-draft';
import type { CheckoutReview } from './checkout.types';
import { deliveryErrors, phoneDigits } from './validation';

const open = defineModel<boolean>('open', { required: true });
const emit = defineEmits<{ 'back-to-cart': [] }>();
const id = useId();
const dialog = ref<HTMLDialogElement | null>(null);
const stepHeading = ref<HTMLElement | null>(null);
const deliveryForm = ref<HTMLFormElement | null>(null);
const step = ref<'delivery' | 'review'>('delivery');
const review = ref<CheckoutReview | null>(null);
const loading = ref(false);
const reviewError = ref('');
const submitError = ref('');
const notice = ref('');
const removed = ref(0);
const showNotes = ref(Boolean(checkoutDraft.notes));
const notesField = ref<HTMLTextAreaElement | null>(null);
const itemCount = computed(() => review.value?.items.reduce((sum, item) => sum + item.quantity, 0) ?? 0);
const emptyCart = computed(() => review.value?.items.length === 0);
const form = useForm({ ...checkoutDraft });
let reviewRequest: AbortController | null = null;

const inputClass =
    'min-h-11 w-full rounded-lg border border-shop-control bg-shop-surface px-3 py-2 text-shop-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent aria-invalid:border-shop-error';
const secondaryClass =
    'min-h-11 rounded-lg border border-shop-control bg-shop-surface px-4 text-sm font-semibold text-shop-ink hover:bg-shop-tint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent disabled:opacity-60';
const linkClass =
    'min-h-11 cursor-pointer text-sm font-semibold text-shop-muted underline underline-offset-4 hover:text-shop-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent disabled:opacity-60';
const primaryClass =
    'min-h-11 w-full rounded-lg bg-shop-accent px-4 text-sm font-semibold text-white hover:bg-shop-accent-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent disabled:opacity-60';

function syncDialog() {
    const panel = dialog.value;
    if (!panel) return;

    if (open.value && !panel.open) {
        panel.showModal();
        panel.scrollTop = 0;
        deliveryForm.value?.querySelector<HTMLElement>('input')?.focus();
        void loadReview();
    } else if (!open.value && panel.open) {
        panel.close();
    }
}

watch(
    () => form.data(),
    (data) => Object.assign(checkoutDraft, data),
);

onMounted(syncDialog);
watch(open, syncDialog, { flush: 'post' });
onBeforeUnmount(() => reviewRequest?.abort());

function reset() {
    reviewRequest?.abort();
    reviewRequest = null;
    form.clearErrors();
    review.value = null;
    reviewError.value = '';
    submitError.value = '';
    notice.value = '';
    removed.value = 0;
    loading.value = false;
    step.value = 'delivery';
}

function onClose() {
    open.value = false;
    reset();
}

function backToCart() {
    open.value = false;
    dialog.value?.close();
    emit('back-to-cart');
}

async function moveTo(nextStep: 'delivery' | 'review', focusError = false) {
    step.value = nextStep;
    await nextTick();
    if (dialog.value) dialog.value.scrollTop = 0;
    const errorField = focusError ? deliveryForm.value?.querySelector<HTMLElement>('[aria-invalid="true"]') : null;
    (errorField ?? stepHeading.value)?.focus();
}

async function loadReview() {
    reviewRequest?.abort();
    const request = new AbortController();
    reviewRequest = request;
    loading.value = true;
    reviewError.value = '';

    try {
        const response = await fetch('/checkout', {
            cache: 'no-store',
            headers: { Accept: 'application/json' },
            signal: request.signal,
        });
        if (!response.ok || !response.headers.get('content-type')?.includes('application/json')) {
            throw new Error('Checkout review was unavailable.');
        }
        const snapshot = (await response.json()) as CheckoutReview;
        if (reviewRequest !== request) return;
        review.value = snapshot;
        // Reloading prunes the cart, so only the first response reports what was removed.
        removed.value += snapshot.unavailableCount;
    } catch {
        if (!request.signal.aborted) {
            review.value = null;
            reviewError.value = 'We couldn’t load your order summary. Try again.';
        }
    } finally {
        if (reviewRequest === request) {
            reviewRequest = null;
            loading.value = false;
        }
    }
}

async function reviewOrder() {
    form.clearErrors();
    notice.value = '';
    submitError.value = '';
    const errors = deliveryErrors(form.data());
    if (Object.keys(errors).length) {
        form.setError(errors);
        await moveTo('delivery', true);
        return;
    }
    await moveTo('review');
    await loadReview();
}

function typePhone(event: Event) {
    const input = event.target as HTMLInputElement;
    input.value = phoneDigits(input.value);
    form.customer_phone = input.value;
    form.clearErrors('customer_phone');
}

async function addNote() {
    showNotes.value = true;
    await nextTick();
    notesField.value?.focus();
}

function placeOrder() {
    const checkoutKey = review.value?.checkoutKey;
    if (!checkoutKey || form.processing || loading.value) return;

    submitError.value = '';
    form.transform((data) => ({
        checkout_key: checkoutKey,
        customer_name: data.customer_name.trim(),
        customer_phone: data.customer_phone.trim(),
        delivery_address: data.delivery_address.trim(),
        notes: data.notes.trim() || null,
    })).post('/checkout', {
        headers: overlayHeaders,
        preserveScroll: (page) => page.component !== 'Store/Confirmation',
        onSuccess: async (page) => {
            if (page.component === 'Store/Confirmation') {
                clearCheckoutDraft();
                dialog.value?.close();
                return;
            }
            notice.value =
                typeof page.props.status === 'string'
                    ? page.props.status
                    : 'Review your updated cart before placing your order.';
            await loadReview();
            stepHeading.value?.focus();
        },
        onError: async (errors) => {
            if (Object.keys(errors).some((key) => key in form.data())) {
                await moveTo('delivery', true);
            } else {
                notice.value = 'Review your updated cart before placing your order.';
                await loadReview();
                stepHeading.value?.focus();
            }
        },
        onHttpException: showSubmitError,
        onNetworkError: showSubmitError,
    });
}

function showSubmitError() {
    submitError.value = 'We couldn’t confirm your order. Try again.';
    return false;
}
</script>

<template>
    <dialog
        ref="dialog"
        :aria-labelledby="`${id}-heading`"
        class="checkout-modal m-auto max-h-[calc(100dvh-2rem)] w-[calc(100%-2rem)] max-w-3xl overflow-y-auto overscroll-contain rounded-2xl border border-shop-line bg-shop-surface p-0 text-shop-ink backdrop:bg-shop-ink/60 sm:max-h-[calc(100dvh-3rem)]"
        @close="onClose"
        @cancel="form.processing && $event.preventDefault()"
    >
        <div
            class="sticky top-0 z-10 flex items-center justify-between gap-3 border-b border-shop-line bg-shop-surface px-4 py-3 sm:px-6"
        >
            <h2 :id="`${id}-heading`" class="text-xl font-semibold tracking-tight">Checkout</h2>
            <button
                type="button"
                aria-label="Close"
                class="grid size-11 cursor-pointer place-items-center rounded-lg text-lg text-shop-muted hover:bg-shop-tint hover:text-shop-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent disabled:opacity-60"
                :disabled="form.processing"
                @click="dialog?.close()"
            >
                ✕
            </button>
        </div>

        <ol aria-label="Checkout steps" class="grid grid-cols-2 gap-1.5 px-4 pt-3 text-xs font-semibold sm:px-6">
            <li
                v-for="(label, index) in ['Delivery', 'Review']"
                :key="label"
                :aria-current="(step === 'delivery') === (index === 0) ? 'step' : undefined"
                class="border-t-3 border-shop-line pt-1.5 text-shop-muted aria-[current=step]:border-shop-accent aria-[current=step]:text-shop-accent"
            >
                {{ index + 1 }}. {{ label }}
            </li>
        </ol>

        <div class="grid md:grid-cols-[minmax(0,1.25fr)_minmax(0,1fr)] md:grid-rows-[auto_1fr] md:pt-3">
            <aside
                aria-label="Your order"
                class="mt-3 border-y border-shop-line bg-shop-canvas px-4 sm:px-6 md:col-start-2 md:row-start-1 md:mt-0 md:border-y-0 md:border-l md:pt-4"
            >
                <details v-if="review?.items.length" class="md:hidden">
                    <summary
                        class="flex min-h-11 cursor-pointer items-center justify-between gap-3 font-semibold focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                    >
                        <span>Your order ({{ itemCount }}) <span aria-hidden="true">▾</span></span>
                        <span class="tabular-nums">{{ formatMoney(review.totalCents, review.currency) }}</span>
                    </summary>
                    <CheckoutItems :items="review.items" :currency="review.currency" />
                </details>
                <div v-if="review?.items.length" class="hidden md:block">
                    <h3 class="font-semibold">Your order</h3>
                    <CheckoutItems :items="review.items" :currency="review.currency" />
                </div>
                <p v-else-if="emptyCart" role="status" class="py-3 text-sm text-shop-muted">
                    Your cart has no available items.
                </p>
                <p v-else-if="loading" role="status" class="py-3 text-sm text-shop-muted">Loading your order…</p>
                <p v-if="removed > 0" role="status" class="mb-3 rounded-lg bg-shop-tint px-3 py-2 text-sm">
                    {{ removed === 1 ? 'An unavailable item was removed.' : 'Unavailable items were removed.' }}
                </p>
            </aside>

            <div class="grid content-start gap-3 p-4 sm:px-6 md:col-start-1 md:row-span-2 md:row-start-1 md:pt-1">
                <form
                    v-if="step === 'delivery'"
                    :id="`${id}-delivery`"
                    ref="deliveryForm"
                    class="grid gap-3"
                    novalidate
                    @submit.prevent="reviewOrder"
                >
                    <h3 ref="stepHeading" tabindex="-1" class="sr-only">Delivery details</h3>
                    <div class="grid gap-1">
                        <label :for="`${id}-customer-name`" class="text-sm font-semibold">Full name</label>
                        <input
                            :id="`${id}-customer-name`"
                            v-model="form.customer_name"
                            name="customer_name"
                            @input="form.clearErrors('customer_name')"
                            autocomplete="name"
                            maxlength="120"
                            required
                            :class="inputClass"
                            :aria-invalid="Boolean(form.errors.customer_name)"
                            :aria-describedby="form.errors.customer_name ? `${id}-customer-name-error` : undefined"
                        />
                        <p
                            v-if="form.errors.customer_name"
                            :id="`${id}-customer-name-error`"
                            class="text-sm text-shop-error"
                        >
                            {{ form.errors.customer_name }}
                        </p>
                    </div>
                    <div class="grid gap-1">
                        <label :for="`${id}-customer-phone`" class="text-sm font-semibold">Phone number</label>
                        <input
                            :id="`${id}-customer-phone`"
                            :value="form.customer_phone"
                            name="customer_phone"
                            type="tel"
                            autocomplete="tel-national"
                            inputmode="numeric"
                            @input="typePhone"
                            required
                            :class="inputClass"
                            :aria-invalid="Boolean(form.errors.customer_phone)"
                            :aria-describedby="form.errors.customer_phone ? `${id}-customer-phone-error` : undefined"
                        />
                        <p
                            v-if="form.errors.customer_phone"
                            :id="`${id}-customer-phone-error`"
                            class="text-sm text-shop-error"
                        >
                            {{ form.errors.customer_phone }}
                        </p>
                    </div>
                    <div class="grid gap-1">
                        <label :for="`${id}-delivery-address`" class="text-sm font-semibold">Delivery address</label>
                        <textarea
                            :id="`${id}-delivery-address`"
                            v-model="form.delivery_address"
                            name="delivery_address"
                            @input="form.clearErrors('delivery_address')"
                            autocomplete="street-address"
                            rows="2"
                            maxlength="320"
                            required
                            :class="inputClass"
                            :aria-invalid="Boolean(form.errors.delivery_address)"
                            :aria-describedby="
                                form.errors.delivery_address ? `${id}-delivery-address-error` : undefined
                            "
                        ></textarea>
                        <p
                            v-if="form.errors.delivery_address"
                            :id="`${id}-delivery-address-error`"
                            class="text-sm text-shop-error"
                        >
                            {{ form.errors.delivery_address }}
                        </p>
                    </div>
                    <div v-if="showNotes || form.errors.notes" class="grid gap-1">
                        <label :for="`${id}-notes`" class="text-sm font-semibold">
                            Delivery notes <span class="font-normal text-shop-muted">(optional)</span>
                        </label>
                        <textarea
                            :id="`${id}-notes`"
                            ref="notesField"
                            v-model="form.notes"
                            name="notes"
                            rows="2"
                            maxlength="500"
                            :class="inputClass"
                            :aria-invalid="Boolean(form.errors.notes)"
                            :aria-describedby="form.errors.notes ? `${id}-notes-error` : undefined"
                        ></textarea>
                        <p v-if="form.errors.notes" :id="`${id}-notes-error`" class="text-sm text-shop-error">
                            {{ form.errors.notes }}
                        </p>
                    </div>
                    <button
                        v-else
                        type="button"
                        class="min-h-11 cursor-pointer justify-self-start text-sm font-semibold text-shop-accent hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent"
                        @click="addNote"
                    >
                        + Add delivery note
                    </button>
                </form>

                <template v-else>
                    <h3 ref="stepHeading" tabindex="-1" class="sr-only">Review order</h3>
                    <p v-if="notice" role="status" class="rounded-lg bg-shop-tint px-3 py-2 text-sm">{{ notice }}</p>
                    <section
                        class="grid gap-1 rounded-lg border border-shop-line p-3 text-sm"
                        :aria-labelledby="`${id}-delivery-review`"
                    >
                        <h4 :id="`${id}-delivery-review`" class="font-semibold">Delivery details</h4>
                        <p class="wrap-break-word">{{ form.customer_name }} · {{ form.customer_phone }}</p>
                        <p class="wrap-break-word whitespace-pre-line">{{ form.delivery_address }}</p>
                        <p v-if="form.notes.trim()" class="wrap-break-word whitespace-pre-line text-shop-muted">
                            {{ form.notes }}
                        </p>
                    </section>
                </template>
            </div>

            <div
                class="grid content-end gap-2 px-4 pb-4 text-center sm:px-6 md:col-start-2 md:row-start-2 md:border-l md:border-shop-line md:bg-shop-canvas md:pb-5"
            >
                <div
                    v-if="review?.items.length"
                    class="hidden justify-between border-t border-shop-line pt-3 text-lg font-semibold md:flex"
                >
                    <span>Total</span>
                    <span class="tabular-nums">{{ formatMoney(review.totalCents, review.currency) }}</span>
                </div>
                <div v-if="reviewError" class="grid justify-items-center gap-2">
                    <p role="alert" class="text-sm text-shop-error">{{ reviewError }}</p>
                    <button type="button" :class="secondaryClass" @click="loadReview">Try again</button>
                </div>
                <p v-if="submitError" role="alert" class="text-sm text-shop-error">{{ submitError }}</p>
                <template v-if="!emptyCart">
                    <button v-if="step === 'delivery'" type="submit" :form="`${id}-delivery`" :class="primaryClass">
                        Review order
                    </button>
                    <button
                        v-else
                        type="button"
                        :class="primaryClass"
                        :disabled="form.processing || loading || !review?.checkoutKey"
                        @click="placeOrder"
                    >
                        {{ form.processing ? 'Placing order…' : 'Place order' }}
                    </button>
                    <p class="text-xs text-shop-muted">No payment now. The store confirms your order.</p>
                </template>
                <button
                    v-if="step === 'review'"
                    type="button"
                    :class="linkClass"
                    :disabled="form.processing"
                    @click="moveTo('delivery')"
                >
                    Edit delivery details
                </button>
                <button type="button" :class="linkClass" :disabled="form.processing" @click="backToCart">
                    Back to cart
                </button>
            </div>
        </div>
    </dialog>
</template>

<style scoped>
:global(html:has(.checkout-modal[open])) {
    overflow: hidden;
}
</style>
