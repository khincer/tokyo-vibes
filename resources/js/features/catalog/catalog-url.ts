import type { CatalogFilters } from './catalog.types';

export function catalogQuery(filters: Partial<CatalogFilters>, page = 1): string {
    const query = new URLSearchParams();
    if (filters.sort) query.set('sort', filters.sort);
    if (filters.category) query.set('category', filters.category);
    if (filters.collection) query.set('collection', filters.collection);
    if (filters.search?.trim()) query.set('search', filters.search.trim());
    if (page > 1) query.set('page', String(page));
    return query.size ? `?${query}` : '';
}

export function catalogUrl(filters: Partial<CatalogFilters>, page = 1): string {
    return `/products${catalogQuery(filters, page)}`;
}

/** Rebuilds the catalog address a product page was opened from. */
export function catalogReturnUrl(productUrl: string): string {
    const query = new URL(productUrl, 'http://store.invalid').searchParams;
    return catalogUrl(
        {
            sort: query.get('sort') ?? undefined,
            category: query.get('category') ?? undefined,
            collection: query.get('collection') ?? undefined,
            search: query.get('search') ?? undefined,
        },
        Number(query.get('page')) || 1,
    );
}
