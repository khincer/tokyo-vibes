import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';

const manifestUrl = new URL('../../public/build/manifest.json', import.meta.url);
const storefrontPages = ['Offer/Index', 'Catalog/Index', 'Catalog/Show', 'Collections/Index', 'Store/Confirmation'];
const adminPages = [
    'Admin/Login',
    'Admin/Dashboard',
    'Admin/Orders',
    'Admin/Order',
    'Admin/Products',
    'Admin/Collections',
    'Admin/Offer',
];

for (const page of [...storefrontPages, ...adminPages]) {
    test(`the production build can load ${page}`, async () => {
        const manifest = JSON.parse(await readFile(manifestUrl, 'utf8'));
        const routeEntry = `resources/js/pages/${page}.vue`;
        assert.ok(manifest[routeEntry]?.isDynamicEntry, `Missing Inertia page: ${page}`);
        assert.ok((await readFile(new URL(manifest[routeEntry].file, manifestUrl))).length > 0);
    });
}

test('the storefront and admin sign-in load the public brand mark', async () => {
    const manifest = JSON.parse(await readFile(manifestUrl, 'utf8'));

    async function loadsBrandMark(entry, visited = new Set()) {
        if (visited.has(entry)) return false;
        visited.add(entry);
        const { file, imports = [] } = manifest[entry];
        const source = await readFile(new URL(file, manifestUrl), 'utf8');
        if (source.includes('/brand/tokyo-vibes.png')) return true;
        for (const dependency of imports) {
            if (await loadsBrandMark(dependency, visited)) return true;
        }
        return false;
    }

    for (const page of ['Catalog/Index', 'Admin/Login']) {
        assert.ok(await loadsBrandMark(`resources/js/pages/${page}.vue`), `Missing brand mark on ${page}`);
    }
    const logo = await readFile(new URL('../../public/brand/tokyo-vibes.png', import.meta.url));
    assert.equal(logo.subarray(0, 8).toString('hex'), '89504e470d0a1a0a');
});
