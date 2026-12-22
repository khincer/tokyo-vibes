# Product Categories Implementation Plan

> **For agentic workers:** use superpowers:executing-plans. Steps use checkbox syntax.

**Goal:** Shoppers browse by product type from a row at the bottom of the home page.

**Architecture:** A `category` column with a fixed set of values. The shop filters on it through the existing query filters; the home page receives the categories that have active products.

**Spec:** `docs/superpowers/specs/2026-12-21-product-categories-design.md`

## Global Constraints

- Values `shirt`, `mug`, `sweater`, `cap`; labels Shirts, Mugs, Sweaters, Caps; default `shirt`.
- Empty categories show "Coming soon" and are not links.
- Forward-only migration.

## Review Focus

- Unknown or blank `?category=` shows the whole catalog.
- Inactive or non-NIO products do not make a category available.
- Editing only visibility keeps the stored category.
- Category survives pagination and "Back to shop".
- Seed data that omits the column still inserts.

### Task 1: Data, filtering and admin

**Files:** create `database/migrations/2026_12_21_000002_add_product_categories.rs`; modify `src/http/handlers/{catalog,admin_catalog,offer}.rs`; test `tests/catalog.rs`.

**Produces:** `product.category: String`, `filters.category`, home prop `stockedCategories: Vec<String>`, admin form field `category`.

- [ ] Write failing tests: `the_shop_filters_by_category`, `the_home_page_reports_stocked_categories`, `admins_store_only_known_categories`
- [ ] `cargo test --test catalog` fails
- [ ] Implement; `cargo test` passes

### Task 2: Interface

**Files:** create `resources/js/features/catalog/{categories.ts,CategoryRow.vue}`; modify `catalog.types.ts`, `catalog-url.ts`, `CatalogScreen.vue`, `OfferScreen.vue`, `offer.types.ts`, `AdminProductEditor.vue`, `admin.types.ts`.

- [ ] Home row, shop filter, admin select
- [ ] `npm run types:check`, lint, build
- [ ] Browser check at desktop and phone widths
