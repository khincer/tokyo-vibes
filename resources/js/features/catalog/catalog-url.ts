import type { CatalogFilters } from './catalog.types';

export function catalogUrl(filters: Partial<CatalogFilters>, page = 1): string {
    const query = new URLSearchParams();
    if (filters.sort) query.set('sort', filters.sort);
    if (filters.collection) query.set('collection', filters.collection);
    if (filters.search?.trim()) query.set('search', filters.search.trim());
    if (page > 1) query.set('page', String(page));
    return query.size ? `/products?${query}` : '/products';
}
