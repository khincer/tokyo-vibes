interface ProductVariant {
    id: number;
    name: string;
}

export interface CatalogProduct {
    id: number;
    name: string;
    slug: string;
    description: string;
    price_cents: number;
    image_path: string | null;
    requires_variant: boolean;
    category: string;
    variants: ProductVariant[];
}

export interface ProductSuggestions {
    title: string;
    href: string;
    products: CatalogProduct[];
}

export interface CatalogCollection {
    id: number;
    name: string;
    slug: string;
    description: string;
    image_path: string | null;
    is_active: boolean;
}

export interface CatalogFilters {
    search: string | null;
    category: string | null;
    collection: string | null;
    sort: string | null;
}

export interface CatalogPageProps {
    products: CatalogProduct[];
    currency: string;
    collections: CatalogCollection[];
    filters: CatalogFilters;
    pagination: { page: number; last_page: number; total: number };
}
