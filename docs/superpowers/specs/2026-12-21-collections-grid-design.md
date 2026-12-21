# Admin Collections grid: design and plan

## Intent

Show what each collection looks like and whether it has products. Approved from the mockup `.superpowers/brainstorm/collections-mockup.html`.

## Design

- Tabs: All, Visible, Hidden, with counts. Filtering happens in the browser; the page already loads every collection. No search, no pagination.
- Grid: 3 columns at `lg`, 2 at `sm`, 1 below.
- Cover: the highlight image, else up to 3 product photos side by side, else "No cover yet". Use the `background_images` the server already returns.
- Each card shows the name, a green "Visible" or grey "Hidden" badge, and "N products" / "1 product". The count includes every NIO product in the collection, visible or not. Legacy USD products are not counted.
- The whole card is a button that opens the existing editor, with the accessible name "Edit collection: {name}". The editor, its uploads and the success notice do not change.
- Keep the "Add collection" button. Subtitle: "Add products to a collection from the Products page."
- Empty states: today's "No collections yet" text, and "No visible collections." / "No hidden collections." for an empty tab.
- No horizontal page scroll at 375px. UI copy in English. Match the Orders and Products tabs and badges.
- Public collection pages and the storefront keep their current output.

## Constraints

- No commits, pushes or deploys. No migrations. Do not change catalog or collection data.
- Never write to the local database. Rust tests use `#[laravel::test]`; browser checks mock every admin request.

## Tasks

1. Failing Rust tests in `tests/admin_collections.rs` (product counts including hidden and excluding USD, guest and non-admin refused), then the admin data in `src/http/handlers/collections.rs`.
2. Failing checks in `tests/frontend/admin-ux.mjs` at 1280px and 375px (tabs, covers, counts, keyboard opening the editor, no overflow), then the UI.
3. Run `cargo test` (with `CARGO_TARGET_DIR=target/verify`), the harness, `npm run types:check`, `npm run check`, `npm run build`, `cargo clippy --all-targets`, `cargo fmt --check`.
