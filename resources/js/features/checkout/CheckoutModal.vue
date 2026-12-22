<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { nextTick, onBeforeUnmount, onMounted, ref, useId, watch } from 'vue';
import { overlayHeaders } from '../cart/cart-overlay';
import OrderSummary from '../orders/OrderSummary.vue';
import { checkoutDraft, clearCheckoutDraft } from './checkout-draft';
import type { CheckoutReview } from './checkout.types';
import { phoneError, phoneHint } from './phone';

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
const form = useForm({ ...checkoutDraft });
let reviewRequest: AbortController | null = null;

const inputClass =
    'min-h-11 w-full rounded-lg border border-shop-control bg-shop-surface px-3 py-2 text-shop-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent aria-invalid:border-shop-error';
const secondaryClass =
    'min-h-11 rounded-lg border border-shop-control bg-shop-surface px-4 text-sm font-semibold text-shop-ink hover:bg-shop-tint focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent disabled:opacity-60';
const primaryClass =
    'min-h-11 rounded-lg bg-shop-accent px-4 text-sm font-semibold text-white hover:bg-shop-accent-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent disabled:opacity-60';

function syncDialog() {
    const panel = dialog.value;
    if (!panel) return;

    if (open.value && !panel.open) {
        panel.showModal();
        panel.scrollTop = 0;
        deliveryForm.value?.querySelector<HTMLElement>('input')?.focus();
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
    review.value = null;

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
        if (reviewRequest === request) review.value = snapshot;
    } catch {
        if (!request.signal.aborted) {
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
    const invalidPhone = phoneError(form.customer_phone);
    if (invalidPhone) {
        form.setError('customer_phone', invalidPhone);
        await moveTo('delivery', true);
        return;
    }
    await moveTo('review');
    await loadReview();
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
        class="checkout-modal m-auto max-h-[calc(100dvh-2rem)] w-[calc(100%-2rem)] max-w-xl overflow-y-auto overscroll-contain rounded-2xl border border-shop-line bg-shop-surface p-0 text-shop-ink backdrop:bg-shop-ink/60 sm:max-h-[calc(100dvh-3rem)]"
        @close="onClose"
        @cancel="form.processing && $event.preventDefault()"
    >
        <div
            class="sticky top-0 z-10 flex items-center justify-between gap-3 border-b border-shop-line bg-shop-surface px-4 py-3 sm:px-6"
        >
            <h2 :id="`${id}-heading`" class="text-xl font-semibold tracking-tight">Checkout</h2>
            <button type="button" :class="secondaryClass" :disabled="form.processing" @click="dialog?.close()">
                Close
            </button>
        </div>

        <div class="grid gap-4 p-4 sm:p-6">
            <ol aria-label="Checkout steps" class="flex flex-wrap gap-x-4 gap-y-1 text-sm text-shop-muted">
                <li
                    :aria-current="step === 'delivery' ? 'step' : undefined"
                    class="aria-[current=step]:font-semibold aria-[current=step]:text-shop-accent"
                >
                    1. Delivery details
                </li>
                <li
                    :aria-current="step === 'review' ? 'step' : undefined"
                    class="aria-[current=step]:font-semibold aria-[current=step]:text-shop-accent"
                >
                    2. Review order
                </li>
            </ol>

            <form v-if="step === 'delivery'" ref="deliveryForm" class="grid gap-3" @submit.prevent="reviewOrder">
                <h3 ref="stepHeading" tabindex="-1" class="text-lg font-semibold tracking-tight">Delivery details</h3>
                <div class="grid gap-1">
                    <label :for="`${id}-customer-name`" class="text-sm font-semibold">Full name</label>
                    <input
                        :id="`${id}-customer-name`"
                        v-model="form.customer_name"
                        name="customer_name"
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
                        v-model="form.customer_phone"
                        name="customer_phone"
                        type="tel"
                        autocomplete="tel-national"
                        inputmode="numeric"
                        maxlength="9"
                        required
                        :class="inputClass"
                        :aria-invalid="Boolean(form.errors.customer_phone)"
                        :aria-describedby="`${id}-customer-phone-${form.errors.customer_phone ? 'error' : 'hint'}`"
                    />
                    <p
                        v-if="form.errors.customer_phone"
                        :id="`${id}-customer-phone-error`"
                        class="text-sm text-shop-error"
                    >
                        {{ form.errors.customer_phone }}
                    </p>
                    <p v-else :id="`${id}-customer-phone-hint`" class="text-sm text-shop-muted">{{ phoneHint }}</p>
                </div>
                <div class="grid gap-1">
                    <label :for="`${id}-delivery-address`" class="text-sm font-semibold">Delivery address</label>
                    <textarea
                        :id="`${id}-delivery-address`"
                        v-model="form.delivery_address"
                        name="delivery_address"
                        autocomplete="street-address"
                        rows="2"
                        maxlength="320"
                        required
                        :class="inputClass"
                        :aria-invalid="Boolean(form.errors.delivery_address)"
                        :aria-describedby="form.errors.delivery_address ? `${id}-delivery-address-error` : undefined"
                    ></textarea>
                    <p
                        v-if="form.errors.delivery_address"
                        :id="`${id}-delivery-address-error`"
                        class="text-sm text-shop-error"
                    >
                        {{ form.errors.delivery_address }}
                    </p>
                </div>
                <div class="grid gap-1">
                    <label :for="`${id}-notes`" class="text-sm font-semibold">
                        Delivery notes <span class="font-normal text-shop-muted">(optional)</span>
                    </label>
                    <textarea
                        :id="`${id}-notes`"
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
                <div class="mt-1 flex flex-wrap justify-between gap-2">
                    <button type="button" :class="secondaryClass" @click="backToCart">Back to cart</button>
                    <button type="submit" :class="primaryClass">Review order</button>
                </div>
            </form>

            <template v-else>
                <h3 ref="stepHeading" tabindex="-1" class="text-lg font-semibold tracking-tight">Review order</h3>
                <p v-if="notice" role="status" class="rounded-lg bg-shop-tint px-3 py-2 text-sm">{{ notice }}</p>
                <p v-if="loading" role="status" class="text-sm text-shop-muted">Loading your order summary…</p>
                <div v-else-if="reviewError" class="grid justify-items-start gap-2">
                    <p role="alert" class="text-sm text-shop-error">{{ reviewError }}</p>
                    <button type="button" :class="secondaryClass" @click="loadReview">Try again</button>
                </div>
                <template v-else-if="review">
                    <p
                        v-if="review.unavailableCount > 0"
                        role="status"
                        class="rounded-lg bg-shop-tint px-3 py-2 text-sm"
                    >
                        {{
                            review.unavailableCount === 1
                                ? 'An unavailable item was removed.'
                                : 'Unavailable items were removed.'
                        }}
                    </p>
                    <template v-if="review.items.length && review.checkoutKey">
                        <OrderSummary
                            :items="review.items"
                            :total-cents="review.totalCents"
                            :currency="review.currency"
                        />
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
                        <p class="text-sm text-shop-muted">
                            No payment is collected here. The store will confirm your order.
                        </p>
                    </template>
                    <p v-else role="status" class="text-sm text-shop-muted">Your cart has no available items.</p>
                </template>
                <p v-if="submitError" role="alert" class="text-sm text-shop-error">{{ submitError }}</p>
                <div class="flex flex-wrap justify-between gap-2">
                    <button
                        type="button"
                        :class="secondaryClass"
                        :disabled="form.processing"
                        @click="moveTo('delivery')"
                    >
                        Edit delivery details
                    </button>
                    <button
                        v-if="review?.items.length && review.checkoutKey"
                        type="button"
                        :class="primaryClass"
                        :disabled="form.processing || loading"
                        @click="placeOrder"
                    >
                        {{ form.processing ? 'Placing order…' : 'Place order' }}
                    </button>
                    <button v-else-if="review && !loading" type="button" :class="secondaryClass" @click="backToCart">
                        Back to cart
                    </button>
                </div>
            </template>
        </div>
    </dialog>
</template>

<style scoped>
:global(html:has(.checkout-modal[open])) {
    overflow: hidden;
}
</style>
