# Deploy and recover Tokyo Vibes

Deploy the Rust binary, built frontend assets, and templates as one release. Keep PostgreSQL and any uploaded product images outside the release directory.

## Build and release

1. Run `npm ci`, `npm run build`, and `cargo build --locked --release` on the target platform or a compatible build runner.
2. Stage the `tokyo-vibes` binary, `public/`, and `resources/views/` together. Exclude `public/hot`, which points the app to the Vite development server instead of the built assets. Provide a writable `storage/` directory and run the service from the release directory, or set `APP_BASE_PATH` to it.
3. Configure `APP_ENV=production`, `APP_DEBUG=false`, a persistent secret `APP_KEY`, `DB_CONNECTION=postgres`, `DATABASE_URL`, `SESSION_SECURE_COOKIE=true`, and the store's WhatsApp number and currency. Set `APP_URL` to the public HTTPS origin, not an internal hostname, because printed receipts retain the origin used when they were generated.
4. Take a database backup, then run `./tokyo-vibes migrate --force` as a single release job. Start or restart the HTTP service behind TLS. Check `/up` and load the catalog through the public HTTPS endpoint.

Use a separate, appropriately privileged database role for backups and release migrations where the host supports it. Do not give the production application role the local integration test runner's `CREATEDB` privilege.

## Rehearse before rollout

Use the same binary, assets, and templates you plan to deploy, but point them at a disposable PostgreSQL database and separate product image storage. Use test customer details and an admin created for the rehearsal.

1. Run `node --test tests/frontend/storefront-assets.test.mjs` after the production asset build. An HTTP success response alone does not prove Inertia can load its Vue page.
2. Upload a product image in admin, then restart the app and confirm the public catalog still serves it.
3. Place an order, confirm it in a separate admin session, and download the PNG from the customer session. Open the QR URL in a fresh browser session and match the reference. Confirm that session cannot open the private order page or download its PNG.
4. Cancel the test order and confirm the QR URL reports that the receipt is no longer valid. Complete the isolated restore drill below before production rollout.

## Receipt and customer privacy

- Do not cache authenticated admin pages, private order pages, PNG downloads, or the public receipt verifier at the edge.
- Configure the proxy and monitoring tools to omit query strings from receipt verification logs and exclude checkout bodies from request captures. The public verifier returns only validity and the order reference. It does not authenticate the rest of the image or prove payment.

## Backup and recovery

Schedule encrypted PostgreSQL backups and keep them outside the application host. Use the hosting provider's point-in-time recovery if available; otherwise take a logical backup with `pg_dump --format=custom --file=tokyo-vibes.dump` using a securely supplied database connection. Back up persistent image storage separately; the database contains references, not image bytes.

Restore to an empty, isolated database with `pg_restore --exit-on-error --no-owner --dbname=tokyo_vibes_restore tokyo-vibes.dump`. Never run a restore drill against production. Verify order and order-item counts, open a restored order, and verify an issued receipt against a staging deployment pointed at the restored database. Keep the intended production origin and its HTTPS routing available after recovery so previously issued QR links still work.
