// Run with the project's Vite dev server on localhost:5173 and playwright-core in target/mock-tools.
// All admin responses and submissions stay in this browser harness.
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { test } from 'node:test';
const { chromium } = createRequire(new URL('../../target/mock-tools/package.json', import.meta.url))('playwright-core');
const origin = 'http://localhost:5173';
const product = {
    id: 1,
    name: 'Sample tee',
    slug: 'sample',
    price_cents: 1250,
    is_active: true,
    collection_ids: [],
    variants: [],
    description: '',
    requires_variant: false,
    image_path: null,
};
const order = {
    id: 1,
    order_number: 'TEST-001',
    customer_name: 'Test',
    currency: 'USD',
    total_cents: 1250,
    status: 'pending',
    created_at: '2026-01-01 12:00:00+00',
};
function ordersProps(all, searchParams) {
    const status = searchParams.get('status') ?? '';
    const search = searchParams.get('search') ?? '';
    const found = all.filter((item) =>
        [item.order_number, item.customer_name].some((value) => value.toLowerCase().includes(search.toLowerCase())),
    );
    const counts = Object.fromEntries(
        ['pending', 'confirmed', 'dispatched', 'completed', 'cancelled'].map((name) => [
            name,
            found.filter((item) => item.status === name).length,
        ]),
    );
    const matching = found.filter((item) => !status || item.status === status);
    const last_page = Math.max(1, Math.ceil(matching.length / 25));
    const page = Math.min(Math.max(1, Number(searchParams.get('page') ?? 1)), last_page);
    const orders = matching.slice((page - 1) * 25, page * 25);
    const from = orders.length ? (page - 1) * 25 + 1 : 0;
    const to = orders.length ? from + orders.length - 1 : 0;
    const pagination = { page, last_page, total: matching.length, from, to };
    return { orders, counts, filters: { status, search }, pagination };
}
function productsProps(all, searchParams, collections) {
    const filters = Object.fromEntries(['search', 'collection', 'status'].map((k) => [k, searchParams.get(k)]));
    filters.sort = searchParams.get('sort') ?? 'recent';
    const found = all.filter(
        (item) =>
            item.name.toLowerCase().includes((filters.search ?? '').toLowerCase()) &&
            (!filters.collection || item.collection_ids.includes(1)),
    );
    const active = found.filter((item) => item.is_active).length;
    const counts = { all: found.length, active, inactive: found.length - active };
    const matching = found.filter((item) => !filters.status || item.is_active === (filters.status === 'active'));
    const last_page = Math.max(1, Math.ceil(matching.length / 15));
    const page = Math.min(Math.max(1, Number(searchParams.get('page') ?? 1)), last_page);
    const products = matching.slice((page - 1) * 15, page * 15);
    const from = products.length ? (page - 1) * 15 + 1 : 0;
    const to = products.length ? from + products.length - 1 : 0;
    const pagination = { page, last_page, total: matching.length, from, to };
    return { products, counts, filters, collections, currency: 'NIO', pagination };
}
const emptyBoard = () => ({ pending: [], confirmed: [], dispatched: [] });
function fixture(url, populated) {
    const { pathname, search, searchParams } = new URL(url);
    const products = populated ? [product] : [];
    const orders = populated ? [order] : [];
    const collections = populated
        ? [
              {
                  id: 1,
                  name: 'Sample group',
                  is_active: true,
                  description: '',
                  slug: 'group',
                  background_images: [],
                  product_count: 0,
              },
          ]
        : [];
    const pages = {
        '/admin': [
            'Dashboard',
            {
                hasProducts: populated,
                board: { ...emptyBoard(), pending: orders },
                closed: [],
                counts: { pending: orders.length, confirmed: 0, completed: 0, dispatched: 0, cancelled: 0 },
            },
        ],
        '/admin/orders': ['Orders', ordersProps(orders, searchParams)],
        '/admin/products': ['Products', productsProps(products, searchParams, collections)],
        '/admin/collections': ['Collections', { collections }],
        '/admin/offer': ['Offer', { products, collections, slides: [] }],
    };
    const [name, props] = pages[pathname];
    return { component: 'Admin/' + name, props: { ...props, errors: {} }, url: pathname + search, version: 'test' };
}
for (const width of [1280, 375])
    test('Admin workflow at ' + width + 'px', async () => {
        const browser = await chromium.launch({ channel: 'chrome' });
        try {
            const page = await browser.newPage({ viewport: { width, height: 700 }, serviceWorkers: 'block' });
            page.setDefaultTimeout(5000);
            let populated = false;
            const submissions = [];
            await page.route('**/*', (route) => {
                const req = route.request(),
                    url = new URL(req.url());
                if (url.origin !== origin) return route.abort();
                if (!url.pathname.startsWith('/admin'))
                    return req.method() === 'GET' ? route.continue() : route.abort();
                if (req.method() !== 'GET') submissions.push(req.postDataJSON());
                if (req.method() === 'PATCH') url.pathname = '/admin/products';
                const data = fixture(url, populated);
                if (req.headers()['x-inertia']) return route.fulfill({ json: data, headers: { 'X-Inertia': 'true' } });
                return route.fulfill({
                    contentType: 'text/html',
                    body:
                        '<meta name="viewport" content="width=device-width"><script data-page="app" type="application/json">' +
                        JSON.stringify(data) +
                        '</script><div id="app"></div><script type="module" src="/resources/js/app.ts"></script>',
                });
            });
            const button = (name) => page.getByRole('button', { name, exact: true });
            const link = (name) => page.getByRole('link', { name, exact: true });
            const dialog = page.getByRole('dialog');
            const price = page.getByRole('spinbutton', { name: 'Price (C$)' });
            const publish = page.getByLabel('Publish in shop');
            const escape = async () => {
                await page.keyboard.press('Escape');
                await dialog.waitFor({ state: 'hidden' });
            };
            const visit = async (path) => {
                await page.goto(origin + path);
                await page.locator('h1').waitFor();
                assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
            };
            await visit('/admin');
            assert.equal(await link('View storefront').getAttribute('href'), '/');
            await link('Add your first product').click();
            await dialog.waitFor();
            assert.equal(await price.inputValue(), '');
            assert(!(await publish.isChecked()));
            await page.getByLabel('Product name').fill('Draft');
            assert(await price.evaluate((el) => el.validity.valueMissing));
            await price.fill('0');
            const draft = button('Save as draft');
            const box = await draft.boundingBox();
            assert(box.y >= 0 && box.y + box.height <= 700);
            await draft.focus();
            await page.keyboard.press('Enter');
            await dialog.waitFor({ state: 'hidden' });
            assert.equal(submissions[0].price_cents, 0);
            assert.equal(submissions[0].is_active, false);
            await visit('/admin/offer');
            assert.equal(await link('Preview storefront').getAttribute('href'), '/');
            assert.equal(await link('Add a product').getAttribute('href'), '/admin/products');
            await link('add a collection').click();
            await button('Add collection').click();
            assert(!(await publish.isChecked()));
            await page.getByLabel('Collection name').fill('Group');
            await publish.check();
            await button('Publish collection').click();
            await dialog.waitFor({ state: 'hidden' });
            assert.equal(submissions[1].is_active, true);
            populated = true;
            await visit('/admin/orders');
            if (width === 375) {
                await button('Menu').press('Enter');
                await link('Products').press('Escape');
                assert(
                    await button('Menu').evaluate(
                        (el) => el === document.activeElement && el.matches(':focus-visible'),
                    ),
                );
                await button('Menu').click();
            }
            await link('Products').click();
            const add = button('Add product');
            await add.waitFor();
            assert((await add.boundingBox()).y < 300);
            await add.press('Enter');
            await dialog.waitFor();
            await escape();
            await page.getByText('C$12.50').waitFor();
            await page.getByText('Sample tee', { exact: true }).click();
            assert.equal(await price.inputValue(), '12.5');
            await button('Hide from shop').waitFor();
            await Promise.all([
                page.waitForResponse((response) => response.request().method() === 'PATCH'),
                button('Save product').click(),
            ]);
            assert.equal(submissions[2].price_cents, 1250);
            assert(!('is_active' in submissions[2]));
            await escape();
            await page.getByRole('searchbox').fill('missing');
            await page.getByRole('searchbox').press('Enter');
            await link('Clear filters').click();
            await page.getByText('Sample tee', { exact: true }).waitFor();
            assert.equal(await page.getByRole('searchbox').inputValue(), '');
            await visit('/admin/collections');
            await button('Edit collection: Sample group').click();
            assert(await page.getByLabel('Show in the shop').isChecked());
            await escape();
            await button('Add collection').click();
            await dialog.waitFor();
            await escape();
            await visit('/admin/offer');
            await button('Add slide').click();
            await dialog.waitFor();
            await escape();
        } finally {
            await browser.close();
        }
    });

for (const width of [1280, 375])
    test('Order board at ' + width + 'px', async () => {
        const browser = await chromium.launch({ channel: 'chrome' });
        try {
            const page = await browser.newPage({ viewport: { width, height: 800 }, serviceWorkers: 'block' });
            page.setDefaultTimeout(5000);
            const orders = [
                [1, 'pending', 'NIO', 'Maximiliano-Alejandro Fernández de la Concepción Villavicencio'],
                [2, 'confirmed', 'NIO', 'Ana'],
                [3, 'dispatched', 'USD', 'Luis'],
                [4, 'pending', 'NIO', 'Marta'],
                [5, 'completed', 'USD', 'Elena'],
            ].map(([id, status, currency, customer_name]) => ({
                ...order,
                id,
                status,
                currency,
                customer_name,
                order_number: 'TEST-00' + id,
            }));
            const submissions = [];
            let hidden = 0;
            const data = () => {
                const of = (status) => orders.filter((item) => item.status === status);
                const counts = Object.fromEntries(
                    ['pending', 'confirmed', 'dispatched', 'completed', 'cancelled'].map((s) => [s, of(s).length]),
                );
                counts.pending += hidden;
                const board = { pending: of('pending'), confirmed: of('confirmed'), dispatched: of('dispatched') };
                const closed = orders.filter((item) => ['completed', 'cancelled'].includes(item.status));
                return {
                    component: 'Admin/Dashboard',
                    props: { hasProducts: true, counts, board, closed, errors: {} },
                    url: '/admin',
                    version: 'test',
                };
            };
            await page.route('**/*', async (route) => {
                const req = route.request();
                const url = new URL(req.url());
                if (url.origin !== origin) return route.abort();
                if (!url.pathname.startsWith('/admin'))
                    return req.method() === 'GET' ? route.continue() : route.abort();
                const inertia = { headers: { 'X-Inertia': 'true' } };
                if (req.method() === 'PATCH') {
                    const body = req.postDataJSON();
                    const id = Number(url.pathname.split('/')[3]);
                    submissions.push({ id, ...body });
                    await new Promise((resolve) => setTimeout(resolve, 250));
                    const target = orders.find((item) => item.id === id);
                    if (id === 4) {
                        target.status = 'cancelled';
                        const error = {
                            component: 'Error',
                            props: { status: 409, errors: {} },
                            url: url.pathname,
                            version: 'test',
                        };
                        return route.fulfill({ status: 409, json: error, ...inertia });
                    }
                    target.status = body.status;
                    return route.fulfill({ json: data(), ...inertia });
                }
                if (req.headers()['x-inertia']) return route.fulfill({ json: data(), ...inertia });
                return route.fulfill({
                    contentType: 'text/html',
                    body:
                        '<meta charset="utf-8"><meta name="viewport" content="width=device-width"><script data-page="app" type="application/json">' +
                        JSON.stringify(data()) +
                        '</script><div id="app"></div><script type="module" src="/resources/js/app.ts"></script>',
                });
            });
            const column = (name) => page.getByRole('region', { name, exact: true });
            const action = (name) => page.getByRole('button', { name, exact: true });
            const focused = () => page.evaluate(() => document.activeElement?.id);
            const fits = () => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth);
            const moved = async (id, message) => {
                await page.getByRole('status').getByText(message, { exact: true }).waitFor();
                await page.waitForFunction((expected) => document.activeElement?.id === expected, 'order-link-' + id);
            };

            await page.goto(origin + '/admin');
            await page.getByRole('heading', { level: 1, name: '4 open orders' }).waitFor();
            const boxes = [];
            for (const name of ['To confirm', 'To dispatch', 'On the way'])
                boxes.push(await column(name).boundingBox());
            if (width === 1280) assert(boxes[0].x < boxes[1].x && boxes[1].x < boxes[2].x && boxes[0].y === boxes[2].y);
            else assert(boxes[0].x === boxes[2].x && boxes[0].y < boxes[1].y && boxes[1].y < boxes[2].y);
            assert(await fits());
            assert.match(await column('To dispatch').innerText(), /C\$12\.50/);
            assert.doesNotMatch(await column('On the way').innerText(), /C\$/);
            if (process.env.SHOT_DIR)
                await page.screenshot({
                    path: process.env.SHOT_DIR + '/order-board-' + width + '.png',
                    fullPage: true,
                });

            const confirm = action('Confirm order: TEST-001');
            for (let presses = 0; presses < 30; presses++) {
                await page.keyboard.press('Tab');
                if (await confirm.evaluate((el) => el === document.activeElement)) break;
            }
            assert(await confirm.evaluate((el) => el.matches(':focus-visible')));
            await page.keyboard.press('Enter');
            await page.keyboard.press('Enter');
            await action('Confirm order: TEST-004').click({ force: true });
            await moved(1, 'Order TEST-001 confirmed.');
            assert.deepEqual(submissions, [{ id: 1, status: 'confirmed', from: 'board' }]);
            await column('To dispatch').getByText('TEST-001').waitFor();

            await page.keyboard.press('Tab');
            await page.keyboard.press('Enter');
            await moved(1, 'Order TEST-001 marked as dispatched.');
            await column('On the way').getByText('TEST-001').waitFor();
            await page.keyboard.press('Tab');
            await page.keyboard.press('Enter');
            await moved(1, 'Order TEST-001 marked as completed.');
            assert.deepEqual(
                submissions.map((item) => item.status),
                ['confirmed', 'dispatched', 'completed'],
            );
            assert.equal(await focused(), 'order-link-1');

            await action('Confirm order: TEST-004').press('Enter');
            await page.getByRole('alert').getByText('TEST-004 changed elsewhere', { exact: false }).waitFor();
            await action('Confirm order: TEST-004').waitFor({ state: 'detached' });
            assert.equal(new URL(page.url()).pathname, '/admin');
            assert.equal(await page.getByRole('dialog').count(), 0);

            hidden = 24;
            orders[0].status = 'pending';
            await page.reload();
            const more = column('To confirm').getByRole('link', { name: '24 more in Orders', exact: true });
            assert.equal(await more.getAttribute('href'), '/admin/orders?status=pending');
            assert(await fits());
        } finally {
            await browser.close();
        }
    });

for (const width of [1280, 375])
    test('Orders table at ' + width + 'px', async () => {
        const browser = await chromium.launch({ channel: 'chrome' });
        try {
            const page = await browser.newPage({ viewport: { width, height: 800 }, serviceWorkers: 'block' });
            page.setDefaultTimeout(5000);
            let orders = Array.from({ length: 30 }, (_, index) => ({
                ...order,
                id: index + 1,
                order_number: 'TEST-' + String(index + 1).padStart(3, '0'),
                customer_name:
                    index < 2 ? 'Ana' : index === 2 ? 'Maximiliano-Alejandro Fernández Villavicencio' : 'Guest',
                status: ['pending', 'confirmed', 'dispatched', 'completed', 'cancelled'][index % 5],
                currency: index % 2 ? 'USD' : 'NIO',
            }));
            await page.route('**/*', (route) => {
                const req = route.request();
                const url = new URL(req.url());
                if (url.origin !== origin || req.method() !== 'GET') return route.abort();
                if (!url.pathname.startsWith('/admin')) return route.continue();
                const data = {
                    component: 'Admin/Orders',
                    props: { ...ordersProps(orders, url.searchParams), errors: {} },
                    url: url.pathname + url.search,
                    version: 'test',
                };
                if (req.headers()['x-inertia']) return route.fulfill({ json: data, headers: { 'X-Inertia': 'true' } });
                return route.fulfill({
                    contentType: 'text/html',
                    body:
                        '<meta charset="utf-8"><meta name="viewport" content="width=device-width"><script data-page="app" type="application/json">' +
                        JSON.stringify(data) +
                        '</script><div id="app"></div><script type="module" src="/resources/js/app.ts"></script>',
                });
            });
            const link = (name) => page.getByRole('link', { name, exact: true });
            const search = page.getByRole('searchbox', { name: 'Search orders' });
            const footer = (text) => page.getByText(text, { exact: true }).waitFor();
            const fits = () => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth);
            const at = (query) => page.waitForURL(origin + '/admin/orders' + query);

            await page.goto(origin + '/admin/orders');
            await page.getByRole('heading', { level: 1, name: 'Orders' }).waitFor();
            await footer('1–25 of 30 orders');
            assert(await fits());
            assert.equal(await link('All 30').getAttribute('aria-current'), 'page');
            if (width === 1280) {
                assert.deepEqual(await page.getByRole('columnheader').allInnerTexts(), [
                    'Order',
                    'Customer',
                    'Placed',
                    'Status',
                    'Total',
                ]);
            } else {
                assert.equal(await page.getByRole('table').count(), 0);
                const card = await page.getByRole('listitem').filter({ hasText: 'TEST-001' }).innerText();
                assert(card.indexOf('Ana') < card.indexOf('TEST-001'));
                assert(card.indexOf('C$12.50') < card.indexOf('TEST-001'));
            }
            assert.equal(await link('TEST-002').getAttribute('href'), '/admin/orders/2');
            if (process.env.SHOT_DIR)
                await page.screenshot({
                    path: process.env.SHOT_DIR + '/orders-table-' + width + '.png',
                    fullPage: true,
                });

            await link('Next').press('Enter');
            await at('?page=2');
            await footer('26–30 of 30 orders');
            assert.equal(await link('Next').count(), 0);
            await link('Previous').press('Enter');
            await footer('1–25 of 30 orders');

            await search.fill('Guest');
            await search.press('Enter');
            await at('?search=Guest');
            await footer('1–25 of 27 orders');
            await link('Next').click();
            await at('?search=Guest&page=2');
            await footer('26–27 of 27 orders');

            await link('Pending 5').press('Enter');
            await at('?status=pending&search=Guest');
            await footer('1–5 of 5 orders');
            assert.equal(await link('Pending 5').getAttribute('aria-current'), 'page');
            assert.equal(await search.inputValue(), 'Guest');

            await search.fill('nobody');
            await search.press('Enter');
            await page.getByText('No orders match these filters.').waitFor();
            await link('Clear filters').click();
            await at('');
            await footer('1–25 of 30 orders');
            assert.equal(await search.inputValue(), '');
            assert(await fits());

            orders = [];
            await page.reload();
            await page.getByText('No orders yet.').waitFor();
            assert.equal(await link('Clear filters').count(), 0);
        } finally {
            await browser.close();
        }
    });

for (const width of [1280, 375])
    test('Products grid at ' + width + 'px', async () => {
        const browser = await chromium.launch({ channel: 'chrome' });
        try {
            const page = await browser.newPage({ viewport: { width, height: 800 }, serviceWorkers: 'block' });
            page.setDefaultTimeout(5000);
            const longName = 'Dooms Day 10 - Avengers Doomsday Ensemble with a very long listing name - Black Tee';
            const items = Array.from({ length: 20 }, (_, index) => ({
                ...product,
                id: index + 1,
                name: index ? 'Tee ' + String(index + 1).padStart(2, '0') : longName,
                slug: 'tee-' + (index + 1),
                is_active: index < 18,
                image_path: index < 2 ? '/admin/products/' + (index + 1) + '/image' : null,
                collection_ids: index < 3 ? [1] : [],
            }));
            const collections = [{ id: 1, name: 'Sample group', is_active: true, description: '', slug: 'group' }];
            await page.route('**/*', (route) => {
                const req = route.request();
                const url = new URL(req.url());
                if (url.origin !== origin || req.method() !== 'GET') return route.abort();
                if (!url.pathname.startsWith('/admin')) return route.continue();
                if (url.pathname.endsWith('/image'))
                    return route.fulfill({
                        contentType: 'image/svg+xml',
                        body: '<svg xmlns="http://www.w3.org/2000/svg" width="300" height="400"><rect width="300" height="400" fill="#2b2e2b"/></svg>',
                    });
                const data = {
                    component: 'Admin/Products',
                    props: { ...productsProps(items, url.searchParams, collections), errors: {} },
                    url: url.pathname + url.search,
                    version: 'test',
                };
                if (req.headers()['x-inertia']) return route.fulfill({ json: data, headers: { 'X-Inertia': 'true' } });
                return route.fulfill({
                    contentType: 'text/html',
                    body:
                        '<meta charset="utf-8"><meta name="viewport" content="width=device-width"><script data-page="app" type="application/json">' +
                        JSON.stringify(data) +
                        '</script><div id="app"></div><script type="module" src="/resources/js/app.ts"></script>',
                });
            });
            const link = (name) => page.getByRole('link', { name, exact: true });
            const search = page.getByRole('searchbox', { name: 'Search products' });
            const collection = page.getByRole('combobox', { name: 'Collection' });
            const sort = page.getByRole('combobox', { name: 'Sort by' });
            const footer = (text) => page.getByText(text, { exact: true }).waitFor();
            const fits = () => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth);
            const params = (expected) =>
                page.waitForURL((url) => {
                    const actual = Object.fromEntries(url.searchParams);
                    return (
                        JSON.stringify(Object.entries(actual).sort(([a], [b]) => a.localeCompare(b))) ===
                        JSON.stringify(Object.entries(expected).sort(([a], [b]) => a.localeCompare(b)))
                    );
                });
            const cards = page.getByRole('list', { name: 'Products' }).getByRole('button');

            await page.goto(origin + '/admin/products');
            await page.getByRole('heading', { level: 1, name: 'Products' }).waitFor();
            await footer('1–15 of 20 products');
            assert(await fits());
            assert.equal(await link('All 20').getAttribute('aria-current'), 'page');
            assert.equal(await page.getByRole('button', { name: 'Apply filters' }).count(), 0);
            assert.equal(await cards.count(), 15);
            const boxes = [];
            for (let index = 0; index < 6; index++) boxes.push(await cards.nth(index).boundingBox());
            const columns = width === 1280 ? 5 : 2;
            assert.equal(boxes.filter((box) => box.y === boxes[0].y).length, columns);
            const first = cards.first();
            assert.equal(await first.getAttribute('title'), longName);
            assert.match(await first.innerText(), /C\$12\.50/);
            assert.match(await first.innerText(), /Visible/);
            assert((await page.getByRole('button', { name: longName }).count()) === 1);
            const image = first.locator('img');
            assert.equal(await image.evaluate((el) => getComputedStyle(el).objectFit), 'contain');
            const name = first.getByText(longName);
            assert(await name.evaluate((el) => el.clientHeight <= parseFloat(getComputedStyle(el).lineHeight) * 2 + 1));
            if (process.env.SHOT_DIR)
                await page.screenshot({
                    path: process.env.SHOT_DIR + '/products-grid-' + width + '.png',
                    fullPage: true,
                });

            await first.press('Enter');
            await page.getByRole('dialog').waitFor();
            await page.keyboard.press('Escape');
            await page.getByRole('dialog').waitFor({ state: 'hidden' });

            await link('Next').press('Enter');
            await params({ sort: 'recent', page: '2' });
            await footer('16–20 of 20 products');
            assert.equal(await link('Next').count(), 0);

            await link('Hidden 2').press('Enter');
            await params({ sort: 'recent', status: 'inactive' });
            await footer('1–2 of 2 products');
            assert.match(await cards.first().innerText(), /Hidden/);
            await link('All 20').click();
            await footer('1–15 of 20 products');

            await collection.focus();
            await collection.selectOption('group');
            await params({ sort: 'recent', collection: 'group' });
            await footer('1–3 of 3 products');
            assert(await collection.evaluate((el) => el === document.activeElement));
            await sort.selectOption('name');
            await params({ sort: 'name', collection: 'group' });
            await search.fill('Tee 0');
            assert.equal(new URL(page.url()).searchParams.get('search'), null);
            await search.press('Enter');
            await params({ sort: 'name', collection: 'group', search: 'Tee 0' });
            await footer('1–2 of 2 products');
            assert.equal(await link('All 2').getAttribute('aria-current'), 'page');
            await link('Visible 2').click();
            await params({ sort: 'name', collection: 'group', search: 'Tee 0', status: 'active' });
            assert.equal(await search.inputValue(), 'Tee 0');
            assert.equal(await collection.inputValue(), 'group');

            await search.fill('nobody');
            await search.press('Enter');
            await page.getByText('No products match these filters.').waitFor();
            await link('Clear filters').click();
            await footer('1–15 of 20 products');
            assert.equal(await search.inputValue(), '');
            assert(await fits());
        } finally {
            await browser.close();
        }
    });

for (const width of [1280, 375])
    test('Collections grid at ' + width + 'px', async () => {
        const browser = await chromium.launch({ channel: 'chrome' });
        try {
            const page = await browser.newPage({ viewport: { width, height: 800 }, serviceWorkers: 'block' });
            page.setDefaultTimeout(5000);
            const group = (id, name, is_active, product_count, photos, highlight_image_url = null) => ({
                id,
                name,
                slug: 'group-' + id,
                description: '',
                is_active,
                product_count,
                highlight_image_url,
                image_path: highlight_image_url,
                background_images:
                    highlight_image_url !== null
                        ? [highlight_image_url]
                        : Array.from({ length: photos }, (_, index) => '/admin/photo-' + index + '/image'),
            });
            const all = [
                group(1, 'Dooms Day', true, 10, 3),
                group(2, 'Mock Archive', false, 0, 0),
                group(3, 'Mock Night Market', false, 2, 0, '/admin/highlight/image'),
                group(4, 'A very long collection name that has to wrap on a phone screen', false, 1, 1),
                group(5, 'Mock Sky Rail', false, 0, 0),
            ];
            let items = all;
            await page.route('**/*', (route) => {
                const req = route.request();
                const url = new URL(req.url());
                if (url.origin !== origin || req.method() !== 'GET') return route.abort();
                if (!url.pathname.startsWith('/admin')) return route.continue();
                if (url.pathname.endsWith('/image'))
                    return route.fulfill({
                        contentType: 'image/svg+xml',
                        body: '<svg xmlns="http://www.w3.org/2000/svg" width="300" height="400"><rect width="300" height="400" fill="#2b2e2b"/></svg>',
                    });
                const data = {
                    component: 'Admin/Collections',
                    props: { collections: items, errors: {} },
                    url: url.pathname,
                    version: 'test',
                };
                return route.fulfill({
                    contentType: 'text/html',
                    body:
                        '<meta charset="utf-8"><meta name="viewport" content="width=device-width"><script data-page="app" type="application/json">' +
                        JSON.stringify(data) +
                        '</script><div id="app"></div><script type="module" src="/resources/js/app.ts"></script>',
                });
            });
            const button = (name) => page.getByRole('button', { name, exact: true });
            const cards = page.getByRole('list', { name: 'Collections' }).getByRole('button');
            const fits = () => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth);

            await page.goto(origin + '/admin/collections');
            await page.getByRole('heading', { level: 1, name: 'Collections' }).waitFor();
            await page.getByText('Add products to a collection from the Products page.', { exact: true }).waitFor();
            assert(await fits());
            assert.equal(await cards.count(), 5);
            assert.equal(await button('All 5').getAttribute('aria-pressed'), 'true');
            assert.equal(await button('Edit').count(), 0);
            const boxes = [];
            for (let index = 0; index < 4; index++) boxes.push(await cards.nth(index).boundingBox());
            assert.equal(boxes.filter((box) => box.y === boxes[0].y).length, width === 1280 ? 3 : 1);
            const first = button('Edit collection: Dooms Day');
            assert.equal(await first.locator('img').count(), 3);
            assert.match(await first.innerText(), /10 products/);
            assert.match(await first.innerText(), /Visible/);
            const empty = button('Edit collection: Mock Archive');
            assert.match(await empty.innerText(), /No cover yet/);
            assert.match(await empty.innerText(), /0 products/);
            assert.match(await empty.innerText(), /Hidden/);
            const highlighted = button('Edit collection: Mock Night Market').locator('img');
            assert.equal(await highlighted.count(), 1);
            assert.equal(await highlighted.getAttribute('src'), '/admin/highlight/image');
            assert.match(await cards.nth(3).innerText(), /1 product(?!s)/);
            if (process.env.SHOT_DIR)
                await page.screenshot({
                    path: process.env.SHOT_DIR + '/collections-grid-' + width + '.png',
                    fullPage: true,
                });

            await button('Visible 1').press('Enter');
            assert.equal(await cards.count(), 1);
            assert.equal(await button('Visible 1').getAttribute('aria-pressed'), 'true');
            await button('Hidden 4').press('Enter');
            assert.equal(await cards.count(), 4);

            await empty.press('Enter');
            const dialog = page.getByRole('dialog');
            await dialog.waitFor();
            assert.equal(await dialog.getByLabel('Collection name').inputValue(), 'Mock Archive');
            await page.keyboard.press('Escape');
            await dialog.waitFor({ state: 'hidden' });
            assert(await empty.evaluate((el) => el === document.activeElement));
            assert(await fits());

            items = all.filter((item) => item.is_active);
            await page.reload();
            await button('Hidden 0').click();
            await page.getByText('No hidden collections.', { exact: true }).waitFor();
            items = all.filter((item) => !item.is_active);
            await page.reload();
            await button('Visible 0').click();
            await page.getByText('No visible collections.', { exact: true }).waitFor();
            items = [];
            await page.reload();
            await page.getByText('No collections yet. Create one to group products.', { exact: true }).waitFor();
        } finally {
            await browser.close();
        }
    });

for (const width of [1280, 375])
    test('Offer carousel at ' + width + 'px', async () => {
        const browser = await chromium.launch({ channel: 'chrome' });
        try {
            const page = await browser.newPage({ viewport: { width, height: 800 }, serviceWorkers: 'block' });
            page.setDefaultTimeout(5000);
            const products = [{ id: 1, name: 'Orbit Tee', is_active: true, image_path: '/admin/photo/image' }];
            const collections = [
                { id: 1, name: 'Paper Studio', is_active: false, image_path: null },
                { id: 2, name: 'Dooms Day', is_active: true, image_path: '/admin/cover/image' },
            ];
            const slide = (id, title, product_id, collection_id, is_active = true) => ({
                id,
                title,
                description: '',
                product_id,
                collection_id,
                sort_order: id,
                is_active,
            });
            const longTitle = 'From the Paper Studio with a very long slide title that wraps on a phone';
            const all = [
                slide(1, 'Meet the Orbit Tee', 99, null),
                slide(2, longTitle, null, 1),
                slide(3, 'Doom drop', null, 2),
                slide(4, 'Paused tee', 1, null, false),
            ];
            let slides = all;
            let gone = false;
            const moves = [];
            await page.route('**/*', async (route) => {
                const req = route.request();
                const url = new URL(req.url());
                if (url.origin !== origin) return route.abort();
                if (!url.pathname.startsWith('/admin'))
                    return req.method() === 'GET' ? route.continue() : route.abort();
                if (url.pathname.endsWith('/image'))
                    return route.fulfill({
                        contentType: 'image/svg+xml',
                        body: '<svg xmlns="http://www.w3.org/2000/svg" width="400" height="300"><rect width="400" height="300" fill="#2b2e2b"/></svg>',
                    });
                if (req.method() !== 'GET') {
                    const id = Number(url.pathname.match(/slides\/(\d+)\/position$/)[1]);
                    const { direction } = req.postDataJSON();
                    moves.push({ method: req.method(), id, direction });
                    await new Promise((resolve) => setTimeout(resolve, 150));
                    if (gone) return route.fulfill({ status: 404, body: 'Not found' });
                    const ordered = [...slides].sort((a, b) => a.sort_order - b.sort_order);
                    const from = ordered.findIndex((item) => item.id === id);
                    const to = from + (direction === 'up' ? -1 : 1);
                    [ordered[from], ordered[to]] = [ordered[to], ordered[from]];
                    slides = ordered.map((item, index) => ({ ...item, sort_order: index + 1 }));
                }
                const data = {
                    component: 'Admin/Offer',
                    props: { slides, products, collections, errors: {} },
                    url: '/admin/offer',
                    version: 'test',
                };
                if (req.headers()['x-inertia']) return route.fulfill({ json: data, headers: { 'X-Inertia': 'true' } });
                return route.fulfill({
                    contentType: 'text/html',
                    body:
                        '<meta charset="utf-8"><meta name="viewport" content="width=device-width"><script data-page="app" type="application/json">' +
                        JSON.stringify(data) +
                        '</script><div id="app"></div><script type="module" src="/resources/js/app.ts"></script>',
                });
            });
            const button = (name) => page.getByRole('button', { name, exact: true });
            const rows = page.getByRole('list', { name: 'Slides' }).getByRole('listitem');
            const titles = () => page.getByRole('list', { name: 'Slides' }).getByRole('heading').allInnerTexts();
            const warning = page.getByText('No slides are showing on the storefront.');
            const focused = () => page.evaluate(() => document.activeElement.getAttribute('aria-label'));
            const fits = () => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth);

            await page.goto(origin + '/admin/offer');
            await page.getByRole('heading', { level: 1, name: 'Offer carousel' }).waitFor();
            await page.getByText('Slides show in this order at the top of the Offer page.', { exact: true }).waitFor();
            assert(await fits());
            assert.equal(await rows.count(), 4);
            const missing = await rows.nth(0).innerText();
            assert.match(missing, /Needs attention/);
            assert.match(missing, /Product: no longer available/);
            assert.match(missing, /Choose another product or collection to show this slide\./);
            assert.match(await rows.nth(1).innerText(), /Collection: Paper Studio \(hidden\)/);
            assert.match(await rows.nth(1).innerText(), /Hidden/);
            assert.match(await rows.nth(2).innerText(), /Showing/);
            assert.match(await rows.nth(3).innerText(), /Product: Orbit Tee/);
            assert.match(await rows.nth(3).innerText(), /Hidden/);
            assert.equal(await rows.nth(0).locator('img').count(), 0);
            assert.equal(await rows.nth(2).locator('img').getAttribute('src'), '/admin/cover/image');
            assert.equal(await rows.nth(3).locator('img').getAttribute('src'), '/admin/photo/image');
            assert.equal(await warning.count(), 0);
            assert(await button('Move up: Meet the Orbit Tee').isDisabled());
            assert(await button('Move down: Paused tee').isDisabled());
            if (process.env.SHOT_DIR)
                await page.screenshot({
                    path: process.env.SHOT_DIR + '/offer-carousel-' + width + '.png',
                    fullPage: true,
                });

            await button('Move down: Meet the Orbit Tee').press('Enter');
            await page.keyboard.press('Enter');
            assert(await button('Move down: Doom drop').isDisabled());
            await page.getByRole('status').getByText('Meet the Orbit Tee moved to position 2 of 4.').waitFor();
            assert.deepEqual(moves, [{ method: 'PATCH', id: 1, direction: 'down' }]);
            assert.deepEqual(await titles(), [longTitle, 'Meet the Orbit Tee', 'Doom drop', 'Paused tee']);
            assert.equal(await focused(), 'Move down: Meet the Orbit Tee');

            await button('Move up: Meet the Orbit Tee').press('Enter');
            await page.getByRole('status').getByText('Meet the Orbit Tee moved to position 1 of 4.').waitFor();
            assert.equal(await focused(), 'Move down: Meet the Orbit Tee');

            gone = true;
            await button('Move down: Doom drop').press('Enter');
            await page.getByRole('alert').getByText('Doom drop could not be moved.', { exact: false }).waitFor();
            assert.equal(await page.getByRole('dialog').count(), 0);
            gone = false;

            await button('Edit slide: Doom drop').press('Enter');
            const dialog = page.getByRole('dialog');
            await dialog.waitFor();
            assert.equal(await dialog.getByLabel('Slide title').inputValue(), 'Doom drop');
            await page.keyboard.press('Escape');
            await dialog.waitFor({ state: 'hidden' });
            assert(await fits());

            slides = all.filter((item) => item.id !== 3);
            await page.reload();
            await warning.waitFor();
            assert(await fits());
        } finally {
            await browser.close();
        }
    });
