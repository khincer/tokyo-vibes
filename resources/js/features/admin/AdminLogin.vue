<script setup lang="ts">
import { Form, Head, Link } from '@inertiajs/vue3';
import AdminShell from './AdminShell.vue';
import { fieldClass, inputClass, panelClass, primaryButton, textLink } from './admin.ui';
</script>

<template>
    <Head title="Admin sign in" />
    <AdminShell>
        <div class="mx-auto mt-5 w-full max-w-md sm:mt-14">
            <section :class="[panelClass, 'p-5 sm:p-8']">
                <h1 class="text-3xl font-semibold tracking-tight">Admin sign in</h1>
                <p class="mt-2 text-shop-muted">Manage your store’s products and orders.</p>
                <Form
                    action="/admin/login"
                    method="post"
                    :reset-on-error="['password']"
                    class="mt-6 grid gap-4"
                    #default="{ errors, processing }"
                >
                    <div :class="fieldClass">
                        <label for="admin-email" class="text-sm font-semibold">Email</label>
                        <input
                            id="admin-email"
                            :class="inputClass"
                            name="email"
                            type="email"
                            maxlength="255"
                            autocomplete="username"
                            required
                            :aria-invalid="Boolean(errors.email)"
                            :aria-describedby="errors.email ? 'admin-email-error' : undefined"
                        />
                        <p v-if="errors.email" id="admin-email-error" role="alert" class="text-sm text-shop-error">
                            {{ errors.email }}
                        </p>
                    </div>
                    <div :class="fieldClass">
                        <label for="admin-password" class="text-sm font-semibold">Password</label>
                        <input
                            id="admin-password"
                            :class="inputClass"
                            name="password"
                            type="password"
                            autocomplete="current-password"
                            required
                            :aria-invalid="Boolean(errors.password)"
                            :aria-describedby="errors.password ? 'admin-password-error' : undefined"
                        />
                        <p
                            v-if="errors.password"
                            id="admin-password-error"
                            role="alert"
                            class="text-sm text-shop-error"
                        >
                            {{ errors.password }}
                        </p>
                    </div>
                    <button type="submit" :class="primaryButton" :disabled="processing">
                        {{ processing ? 'Signing in…' : 'Sign in' }}
                    </button>
                </Form>
            </section>
            <Link href="/" :class="[textLink, 'mt-2']">Back to shop</Link>
        </div>
    </AdminShell>
</template>
