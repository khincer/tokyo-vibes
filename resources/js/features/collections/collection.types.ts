import type { CatalogCollection } from '../catalog/catalog.types';

export interface CollectionWithImages extends CatalogCollection {
    background_images: string[];
}
