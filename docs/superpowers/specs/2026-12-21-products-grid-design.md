# Admin Products grid: design and plan

## Intent

More products per screen and faster filtering. Approved from the mockup `.superpowers/brainstorm/products-mockup.html`.

## Design

- Keep 15 per page, the existing query parameters (`search`, `collection`, `status`, `sort`, `page`), the editor dialog, `?create=1` and the success notice.
- Visibility becomes tabs: All, Visible (`active`), Hidden (`inactive`), with counts that reflect the current search and collection.
- Collection and sort apply on change; search applies on Enter. No "Apply filters" button. Changing a filter returns to page 1 and keeps the others.
- A page below 1 or past the end is clamped to a real page.
- Grid: 5 columns at `xl`, 4 at `lg`, 3 at `md`, 2 below. Images are shown whole (`object-contain`) in a short fixed-height area. Names clamp to two lines, with the full name available as the card's accessible name and `title`.
- Each card shows price and a badge: green "Visible", grey "Hidden".
- Footer is always shown when there are results: "1–15 of 40 products", Previous and Next.
- Empty states stay as today, with "Clear filters" when filtered.
- No horizontal page scroll at 375px. UI copy in English. Reuse `admin.ui.ts` and match the Orders page tabs and footer.

## Constraints

- No commits, pushes or deploys. No migrations. Do not change catalog data, prices or currency.
- Never write to the local database. Rust tests use `#[laravel::test]`; browser checks mock every admin request.

## Tasks

1. Failing Rust tests (visibility counts under search and collection, clamped page, `from`/`to`), then the handler. Keep the existing pagination test passing.
2. Failing checks in `tests/frontend/admin-ux.mjs` at 1280px and 375px (tabs, apply on change, Enter search, keyboard opening a card, footer, no overflow), then the UI.
3. Run `cargo test` (with `CARGO_TARGET_DIR=target/verify`), the harness, `npm run types:check`, `npm run check`, `npm run build`, `cargo clippy --all-targets`, `cargo fmt --check`.
