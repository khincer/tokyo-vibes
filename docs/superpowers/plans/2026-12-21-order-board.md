# Admin Order Board Implementation Plan

> **For agentic workers:** use superpowers:executing-plans task by task.

**Goal:** Replace the admin dashboard with an order board.

**Architecture:** The dashboard handler sends open orders grouped by status plus recently closed ones; a Vue screen renders them and posts to the existing status endpoint.

**Tech Stack:** Laravel for Rust 0.1.4, Inertia v3, Vue 3, TypeScript, Tailwind 4.

**Spec:** `docs/superpowers/specs/2026-12-21-order-board-design.md`

## Global Constraints

- No commits, pushes or deploys. Keep all existing uncommitted changes.
- Never write to the local database. Rust tests use `#[laravel::test]` isolation; browser checks mock every admin request.
- No migrations. No catalog or currency changes (C$ for new orders, historical USD stays USD).
- UI copy in English. Match `admin.ui.ts` patterns.

## Review Focus

- Order changed in another tab: board stays, explains, reloads.
- Double click or Enter repeat: one request.
- More than 20 open orders in a column: true count and a link to Orders.
- Long customer name at 375px: wraps, no horizontal page scroll.
- No orders or no products: setup prompt and empty columns still make sense.

### Task 1: Dashboard data and return target

**Files:** Modify `src/http/handlers/admin.rs`; test `tests/order_board.rs` (new).

**Produces:** Inertia props `board: { pending, confirmed, dispatched }` (each `OrderSummary[]`, oldest first, max 20), `closed: OrderSummary[]` (max 5, newest first), existing `counts`, `hasProducts`. `UpdateStatus` gains optional `from`, only `"board"`.

- [ ] Write failing tests: `the_board_groups_open_orders_oldest_first_with_closed_history` (includes a USD order that keeps `currency = USD`), `a_column_is_capped_at_20_while_counts_stay_true`, `board_actions_return_to_the_dashboard_and_walk_every_transition` (pending → confirmed → dispatched → completed with `from=board`, redirect `/admin`), `stale_and_unknown_requests_are_rejected` (409 on a skipped step, invalid `from` rejected, guest and non-admin refused).
- [ ] Run `cargo test --test order_board`; expect FAIL.
- [ ] Implement.
- [ ] Run `cargo test`; expect all pass.

### Task 2: Board UI

**Files:** Modify `resources/js/features/admin/AdminDashboard.vue`, `resources/js/pages/Admin/Dashboard.vue`, `AdminOrderStatus.vue`, `AdminOrderList.vue` (fixed column widths so rows align); create `AdminOrderBoard.vue` if the dashboard grows unwieldy; update `tests/frontend/admin-ux.mjs`.

**Consumes:** Task 1 props.

- [ ] Update the browser harness with failing checks at 1280px and 375px: three columns (stacked on mobile), no horizontal scroll, Tab and Enter drive each transition, one request per activation, a mocked 409 shows the message, focus stays on the moved order.
- [ ] Run `node --test tests/frontend/admin-ux.mjs`; expect FAIL.
- [ ] Implement. Verify the Inertia v3 option for handling a non-Inertia 409 in the installed types before using it.
- [ ] Run the harness, `npm run types:check`, `npm run check`, `npm run build`, `cargo clippy --all-targets`, `cargo fmt --check`; report pre-existing failures separately.
