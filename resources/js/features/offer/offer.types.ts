import type { CatalogProduct } from '../catalog/catalog.types';
import type { CollectionWithImages } from '../collections/collection.types';

export interface OfferSlide {
    id: number;
    title: string;
    description: string | null;
    image_path: string | null;
    href: string;
}

export interface OfferPageProps {
    products: CatalogProduct[];
    currency: string;
    collections: CollectionWithImages[];
    slides: OfferSlide[];
    stockedCategories: string[];
}
