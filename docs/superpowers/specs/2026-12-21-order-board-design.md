# Admin order board

## Intent

The admin dashboard should show every open order with its next step, so a small shop can process the day's orders in one place. Approved by Kirk (option B).

## Design

- Route `/admin` keeps the nav label "Dashboard". The heading reads "{n} open order(s)".
- Three columns: **To confirm** (`pending`, "Confirm order"), **To dispatch** (`confirmed`, "Mark as dispatched"), **On the way** (`dispatched`, "Mark as completed").
- Open orders are listed oldest first. Each column loads at most 20 and shows the true count; the rest are reached through the Orders view.
- "Recently closed" lists the latest 5 `completed` or `cancelled` orders.
- Each card shows customer, order number, date and total in the order's own currency, and links to the order detail.
- Columns stack on narrow screens.
- The Orders view stays the full list and history.

## Actions and safeguards

- Cards use the existing `PATCH /admin/orders/{id}/status`, so transition rules, idempotency, confirmation token and admin check are unchanged.
- The board sends `from=board` so the response returns to `/admin`. Any other value is rejected; no caller-supplied URL is followed.
- Cancel is not on the board. It stays on the order detail page behind its existing confirmation.
- One action at a time: all board buttons are disabled while one is in flight.
- A rejected transition (the order changed elsewhere) keeps the admin on the board, says so, and reloads the data.
- After a successful action the result is announced and keyboard focus stays on that order.

## Status colors

Pending amber, confirmed blue, dispatched violet, completed green, cancelled grey, each with a text label.

## Approaches

- **A, sidebar and table:** better for searching many orders; rebuilds every admin page. Not chosen.
- **B, order board:** fastest daily processing; crowded with many open orders. Chosen.

## Non-goals

No drag and drop, no new migrations, no catalog, price or currency changes, no sidebar.
