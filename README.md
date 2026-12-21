# Tokyo Vibes

Tokyo Vibes is a storefront for a catalog with product variants and manual order fulfillment. The application uses Laravel Rust, Vue 3 with Inertia, and PostgreSQL.

## Local development

Install Rust via Rustup, Node.js 24 LTS, and PostgreSQL. Rustup reads the pinned toolchain from `rust-toolchain.toml`. If you use the Laravel CLI, use the [native Laravel 0.4.0 CLI](https://github.com/laravel/cli-releases/releases/tag/v0.4.0), not the Composer-based PHP installer. Cargo can run application commands without the CLI.

Start the optional development database with `docker compose up -d --wait postgres`. If you already run PostgreSQL, create a dedicated role and database named `tokyo_vibes` and update `DATABASE_URL` to match. Compose binds PostgreSQL to loopback port 55432. Its password and volume are for development only.

```powershell
Copy-Item .env.example .env
cargo run --locked -- key:generate
cargo run --locked -- migrate
npm ci
npm run build
cargo run --locked
```

Open http://localhost:8000. For Vite hot reloading, run `npm run dev:vite` alongside the Rust server. Use `STORE_WHATSAPP_NUMBER` for the store's international WhatsApp number (digits only). New listings and orders use Nicaraguan córdobas (NIO), stored as centavos. The store ignores legacy `STORE_CURRENCY` values. Before migrating a USD catalog, archive active listings and back up the catalog. Legacy USD products stay hidden and historical orders keep their original currency. Never roll back to a USD-only binary with NIO listings in place. Restore the matching pre-cutover database and code together, preserving any newer records separately.

## Create an admin and load sample products

Create the first admin after migrating. The command generates a random 12-character password and displays it once after the account is created. Save it in a password manager; avoid capturing the command output in shared logs. It will not promote an existing account or overwrite its password.

```powershell
cargo run --locked -- admin:create "Store Admin" admin@example.com
```

Use `--length 8` for a shorter password (accepted range: 8–72 characters). The 12-character default is recommended over the shorter minimum.

Sign in at `/admin/login`. To populate a local demo catalog instead of entering products by hand, run:

```powershell
cargo run --locked -- db:seed demo_catalog
```

The demo seeder accepts only local and test environments. It does not create accounts, and rerunning it leaves existing products unchanged.

## Manage the catalog and Offer page

In **Admin → Products**, add a product and optionally upload a cover image. A product's URL is generated from its name when it is created and stays the same if the name changes.

Create groups in **Admin → Collections**, then assign products to them in the product editor. Upload a collection highlight image to use it on the homepage. With no highlight, collection cards use photos from the collection’s latest visible products.

In **Admin → Offer**, add homepage slides linking to products or collections. Lower positions appear first; slides linking to hidden items do not appear. The homepage also shows the five newest products and three newest visible collections. Browse all visible collections at `/collections` and the full catalog at `/products`.

Shoppers open the cart from the storefront header. **Place order** opens checkout for delivery details and a final review before submission.

## Checks

For local integration tests, use a disposable PostgreSQL server or a dedicated development role with `CREATEDB`. Laravel creates separate, numbered databases for the test suite. Never point `.env.testing` or the test command at production.

```powershell
npm run types:check
npm run check
npm run build
node --test tests/frontend/storefront-assets.test.mjs
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Run the asset test after the build. It checks that the release includes the storefront and admin pages returned by Inertia routes.

## Deployment

Build with `cargo build --locked --release` and `npm ci && npm run build`. Deploy the binary with `public/`, `resources/views/`, and a writable `storage/` directory. Set `APP_ENV=production`, `APP_DEBUG=false`, and `APP_URL` to the storefront's public HTTPS origin so receipt QR codes resolve outside the store. Supply production secrets through the host and run migrations once as a separate release step. Put catalog files on persistent storage and schedule PostgreSQL backups. Confirm that a backup restores to a separate database before opening the store.

See the [deployment and restore guide](docs/deployment.md) for operational checks and the [storefront implementation plan](docs/superpowers/specs/2026-12-02-storefront-design.md) for checkout, admin confirmation, and public QR receipt verification.
