# Admin offer carousel: design and plan

## Intent

Show what the storefront carousel will display, and why a slide is not showing. Approved from the mockup `.superpowers/brainstorm/carousel-mockup.html`.

## Design

- One row per slide in `sort_order`, `id` order: up and down buttons with the 1-based position, a picture, title, target line, status badge and Edit.
- Status, in this priority: "Needs attention" (target is not in the admin's product or collection list; text "Product: no longer available" plus "Choose another product or collection to show this slide."), "Hidden" (slide is off, or its target is hidden, marked "(hidden)" on the target line), "Showing".
- A warning "No slides are showing on the storefront." with the rule, when slides exist and none is "Showing". "Showing" must match what the public Offer page actually renders.
- Picture: the collection's cover, or the product image when the product is visible; otherwise a placeholder.
- Reorder: `PATCH /admin/offer/slides/{id}/position` with `direction` `up` or `down`. Admin only. In one transaction, swap with the neighbour and renumber so ties and gaps cannot stall a move. Moving past either end changes nothing. Unknown slide is 404, other directions are rejected. Follow the project's handler conventions.
- While a move is in flight, the move buttons are disabled. Keyboard focus stays on the moved slide, and the result is announced.
- The add and edit dialog, removal, success notice and existing empty states stay. "Preview storefront" and "Add slide" stay. Subtitle: "Slides show in this order at the top of the Offer page."
- Rows stack at 375px with no horizontal page scroll. UI copy in English. Reuse `admin.ui.ts` and the badge style of the other admin pages.

## Constraints

- No commits, pushes or deploys. No migrations. Do not change slide, product or collection data.
- Never write to the local database. Rust tests use `#[laravel::test]`; browser checks mock every admin request.

## Tasks

1. Failing Rust tests in `tests/admin_offer.rs` (move up and down, ties and gaps, ends, 404, invalid direction, guest and non-admin refused, data needed for pictures), then the handlers and route.
2. Failing checks in `tests/frontend/admin-ux.mjs` at 1280px and 375px (statuses, warning, keyboard reorder, one request per activation, focus, editor still works, no overflow), then the UI.
3. Run `cargo test` (with `CARGO_TARGET_DIR=target/verify`), the harness, `npm run types:check`, `npm run check`, `npm run build`, `cargo clippy --all-targets`, `cargo fmt --check`.
