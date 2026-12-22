# Product categories on the home page

## Intent

Shoppers can browse by product type (shirt, mug, and so on) from the home page. Collections stay what they are: themes such as Dooms Day.

## Approaches

| Option | Trade-off | Outcome |
|---|---|---|
| Fixed list in code | Small change; a new type needs a developer | **Chosen**: types change rarely |
| Categories managed in admin | Flexible; needs a table, screens and an icon picker | Not chosen |
| Reuse collections | No new data; mixes themes with product types | Not chosen |

## Design

**Data.** A new forward-only migration adds `products.category`, required, limited to `shirt`, `mug`, `sweater`, `cap`, with default `shirt`. Existing products become shirts, and the default keeps older inserts (seed data) working.

**Admin.** The product editor gets a required Category select, defaulting to Shirt.

**Home.** A "Shop by category" row at the bottom of the page, after Collections. Each tile has a line icon and a label (Shirts, Mugs, Sweaters, Caps) and links to `/products?category=<value>`. A category with no active products is shown greyed out with "Coming soon" and is not a link. The row wraps to two columns on phones.

**Shop.** A Category filter beside Collection and Sort. It combines with search, collection and sort, is kept across pagination, and is restored by a product page's "Back to shop". An unknown value is ignored.

## Not included

- Admin management of categories.
- A category filter in the admin product list.
- Other home page changes from the review (hero, product names, collections layout, footer).

## Checks

- Feature tests: filtering by category, combined with collection; unknown value ignored; admin create and update store the category and reject unknown values; home props report which categories have products.
- Browser: tiles at desktop and phone widths, keyboard focus, and Back to shop from a filtered list.

## Left to the builder

Icon drawings and tile spacing, following the existing storefront styles.
