# Product page suggestions

## Intent

Give shoppers somewhere to go from a product page.

## Approaches

| Option | Trade-off | Outcome |
|---|---|---|
| Collection row and category row | Rows look alike while the catalog is one collection | **Chosen** |
| One mixed row | Shorter page; hides why items are suggested | Not chosen |

## Design

- **More from {collection}:** newest active items from the product's newest active collection.
- **More {category}s:** newest active items of the same category, skipping the first row.
- **Latest products:** replaces the category row when nothing else of that category is left.
- Up to 5 items per row (4 on phones, 3 or 4 on mid widths, to avoid a lone card). The viewed product and hidden products never appear. Empty rows are omitted.
- Each row has a "View all" link to the matching shop view.

## Not included

Sizes, description, delivery note.
