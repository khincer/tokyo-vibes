# Admin Orders table: design and plan

## Intent

Orders is the full list and history, so every order must be findable. Approved from the mockup `.superpowers/brainstorm/orders-mockup.html`.

## Design

- `/admin/orders?status=&search=&page=`. Admin only, `private, no-store`, encrypted history, as today.
- Sorted by `created_at` descending, then `id` descending. 25 per page.
- Status tabs: All, Pending, Confirmed, Dispatched, Completed, Cancelled, each with a count. Counts reflect the current search. An unknown status means All.
- Search matches order number or customer name, case-insensitive, at most 100 characters. `%`, `_` and `\` match literally. Submitted with Enter; changing search or status returns to page 1.
- A page below 1 or past the end is clamped to a real page.
- Table columns: Order, Customer, Placed, Status, Total (order's own currency). Below the `md` breakpoint, rows become cards with customer and total first. No horizontal page scroll at 375px.
- Footer: "1–25 of 140 orders", Previous and Next.
- Empty states: "No orders yet." and "No orders match these filters." with a way to clear them.
- Board: "N more in Orders" links to that column's status filter; open columns sort by `created_at`, then `id`, ascending.
- UI copy in English. Reuse `admin.ui.ts` styles and `AdminOrderStatus`. Follow the existing Products filter and pagination pattern.

## Constraints

- No commits, pushes or deploys. Keep all uncommitted changes. No migrations.
- Never write to the local database. Rust tests use `#[laravel::test]`; browser checks mock every admin request.

## Tasks

1. Failing Rust tests in `tests/admin_orders.rs` (sorting with ids and dates out of step, paging past 100, status filter, counts under search, literal wildcards, clamped page, guest and non-admin refused, board sort), then the handler in `src/http/handlers/admin.rs`.
2. Failing checks in `tests/frontend/admin-ux.mjs` at 1280px and 375px (tabs, search by keyboard, pagination keeps filters, empty states, no overflow), then the UI. Remove `AdminOrderList.vue` if nothing else uses it.
3. Run `cargo test` (with `CARGO_TARGET_DIR=target/verify`), the harness, `npm run types:check`, `npm run check`, `npm run build`, `cargo clippy --all-targets`, `cargo fmt --check`.
