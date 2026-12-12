# Tokyo Vibes Storefront Implementation Plan

> **For agentic workers:** Use superpowers:executing-plans to work through the tasks and verify each checklist. Keep any delegated writing scoped to one task.

**Goal:** Ship a storefront that captures orders safely and issues publicly verifiable receipts after staff confirmation.

**Architecture:** Laravel Rust owns routes and data; Vue/Inertia renders storefront and admin pages. PostgreSQL owns checkout idempotency and order transitions. Public QR verification is separate from private order and receipt access.

**Tech stack:** Laravel Rust beta, Rust 1.99+, Vue 3/Inertia, Vite, PostgreSQL, WhatsApp Click-to-Chat.

**Spec:** [Storefront design](../specs/2026-12-02-storefront-design.md).

## Global constraints

- No inventory counts, payment gateway, WhatsApp API, or customer accounts.
- Test transaction and concurrency behavior on PostgreSQL, not an in-memory substitute.
- Keep personal information out of WhatsApp and public verification. Never authorize receipt downloads with the QR token.
- Keep the committed toolchain and dependency locks reproducible on Windows and CI.

## Task 1: Build the bootstrap baseline

Files: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.env.example`, `package.json`, frontend lockfile, Vite config, `resources/`, `src/routes/web.rs`, `README.md`.

- [x] Verify the Rust-aware Laravel CLI and exact upstream starter revision; scaffold without replacing this design or the implementation plan.
- [x] Add a Vue/Inertia smoke page; verify the framework can return the expected page component and a production asset build exists.
- [x] Start an isolated PostgreSQL instance, run scaffold migrations, and document repeatable setup without committing secrets.
- [x] Verify `cargo test --locked` and the frontend production build on the pinned sources before extending the scaffold.

## Task 2: Capture and confirm one order

Files: `database/migrations/`, `src/models/`, `src/store/checkout.rs`, `src/http/handlers/store.rs`, `src/http/handlers/admin.rs`, `src/routes/web.rs`, `tests/checkout.rs`.

- [x] Cover duplicate submissions, rollback, stale prices/availability, mismatched variants, cross-session reads, and non-admin writes with PostgreSQL tests. Concurrent duplicate POSTs must resolve to one order and the same receipt location.
- [x] Add product/variant and order/item migrations with amount, ownership, and status constraints. Save currency with the order and keep order detail snapshots when catalog entries are deactivated.
- [x] Implement session checkout for one seeded product, the session-bound order endpoint, the reference-only WhatsApp draft link, and admin confirmation. A retried checkout must find the original order before checking whether the cart is empty.
- [x] Rerun the PostgreSQL cases; verify that a cancelled order cannot be confirmed again.

## Task 3: Issue and verify receipt images

Files: receipt migration, `src/store/receipts.rs`, receipt handlers/routes, and `tests/receipts.rs`.

- [x] Add failing cases for unauthenticated public scans, private PNG access, repeated confirmation, invalidation after cancellation, and QR decoding from the actual PNG bytes.
- [x] Issue one stable opaque token in the confirmation transaction. Render the protected PNG on demand and expose a separate public verification route that returns validity and reference only.
- [x] Verify that the PNG omits customer details, QR access grants no private permissions, and cancelled, unknown, and altered tokens do not validate.

## Task 4: Complete storefront, admin, and deployment

Files: Vue storefront and admin pages under `resources/`, catalog/admin handlers, product image storage configuration, deployment documentation and CI.

- [x] Add request tests for cart limits, inactive products, variant selection, admin-only catalog updates, and invalid status transitions.
- [x] Build catalog, product detail, cart, checkout, order, and admin pages. Limit catalog destruction to deactivation and store uploads on a persistent disk or object store.
- [x] Rehearse the production build locally with PostgreSQL migrations and built assets; exercise checkout, receipt QR verification, and database restore. Document production deployment and recovery in the [runbook](../../deployment.md).

## Local release rehearsal

On December 10, 2026, the optimized build ran with production settings and compiled assets on loopback. All four migrations ran against a disposable PostgreSQL database. Chromium covered cart edits, guest checkout, staff sign-in and order confirmation, product image upload, and PNG download. The downloaded QR worked in a fresh browser without granting private access. It stopped working after cancellation, and changing customer details left the PNG byte-identical. A separate restored database served the confirmed order and valid receipt, and the product image survived a server restart using the same test storage.

The production HTTPS rollout and host-specific backup scheduling are not part of the local rehearsal.
