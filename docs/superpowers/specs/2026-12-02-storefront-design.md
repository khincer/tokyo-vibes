# Tokyo Vibes storefront implementation plan

Build a small Laravel Rust, Vue 3/Inertia, and PostgreSQL storefront with manual order confirmation. No inventory counts, payment gateway, WhatsApp API, or customer accounts are in scope.

## Order journey

1. The customer selects an active product and variant, updates a session cart, and reviews the total and delivery details at checkout.
2. The server validates product and variant ownership, availability, quantities, and prices against PostgreSQL. If availability or pricing changed, the customer reviews the updated cart before resubmitting. Otherwise, one transaction creates a `pending` order and its immutable line-item snapshots. A database-unique checkout key bound to the checkout session returns the same order on retry, including after the cart is cleared.
3. The session-bound confirmation page shows the saved order and opens a WhatsApp draft containing only the order reference. Opening the link does not change the order status. Staff can see pending orders even if the customer never sends a message.
4. An admin confirms the order. The transition records `confirmed_at` and creates one verification token in the same transaction. The customer or an authorized admin can then download a server-rendered PNG with the order reference, itemized totals, confirmation date, and QR. The PNG contains no customer contact or delivery details and does not claim that payment was received.
5. Anyone holding the receipt can scan its QR without signing in. The public HTTPS verifier shows validity and, for a valid receipt, the order reference. The QR carries an opaque, random token and grants no access to the order or PNG. Cancelling an issued order invalidates its receipt; unknown tokens also return an invalid result. Verification does not redeem the receipt or change order state.

## Data and access rules

| Area | Rule |
| --- | --- |
| Catalog | Use integer minor units, unique product slugs, and optional variants. Require a valid active variant on products sold with variants. Deactivate products and variants rather than deleting referenced rows. |
| Orders | Store `orders` and `order_items` in PostgreSQL. Snapshot names, variant labels, unit prices, quantities, totals, and currency; constrain quantities and amounts and enforce variant-to-product ownership. Keep personal information out of public verification and the WhatsApp URL. |
| Status | `pending -> confirmed -> dispatched -> completed`; allow cancellation from `pending` or `confirmed`. Use an atomic transition so concurrent confirmation requests cannot issue multiple receipts. |
| Admin | Build on the scaffold's authentication schema. Provision admin accounts explicitly; require the admin role on reads and writes. Apply CSRF and rate limits to the appropriate session routes. |
| Receipt | Authorize PNG downloads separately from verification. Generate the PNG on demand from the saved snapshot and stable token. Do not publicly cache receipt or verification responses, and redact verification URLs and checkout data from logs and analytics. |

## Approach

Public verification was chosen over a staff-only scanner so recipients can check a receipt without an account. An online token lookup lets the store invalidate a cancelled order immediately; an offline signed QR would not reflect cancellations without an additional lookup. Rendering the PNG on demand avoids a separate image store for the MVP. The tradeoff is that both downloading and verifying require the storefront to be online.

## Implementation order

1. Bootstrap in `tokyo-vibes`. Pin the Laravel Rust beta and toolchain; verify the Rust-aware Laravel CLI, replace the scaffold's React frontend with Vue/Inertia, enable PostgreSQL, and exercise a production build with its frontend assets and views.
2. Build a PostgreSQL-backed vertical slice: one seeded product, session checkout, atomic snapshots, safe retries, a private order receipt page, and admin-only confirmation. Run request and database tests as each behavior lands.
3. Add PNG generation and public QR verification. Test the access boundary, invalidation, and decoding the QR from the actual downloaded image.
4. Expand the slice to the catalog, variants, cart controls, and admin screens. Add deployment configuration, persistent product image storage, and backup coverage before launch.

## Acceptance checks

- [ ] Duplicate and concurrent checkout submissions create exactly one order; failed commits leave the cart intact.
- [ ] Changed prices and unavailable or mismatched variants require cart review; another session cannot view or download the order receipt.
- [ ] An authenticated non-admin cannot manage orders or products; a WhatsApp click never marks an order as confirmed.
- [ ] A pending order has no downloadable PNG; repeated confirmation issues one verification token.
- [ ] A fresh browser with no session can scan a confirmed receipt and see only validity and its reference. A cancelled, unknown, or altered token cannot validate an order.
