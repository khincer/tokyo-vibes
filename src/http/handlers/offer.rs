use std::collections::HashMap;

use laravel::db;
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use super::{catalog, collections};

#[derive(db::FromRow)]
struct SlideTarget {
    id: i64,
    title: String,
    description: String,
    product_slug: Option<String>,
    has_product_image: bool,
    collection_id: Option<i64>,
}

#[derive(Serialize)]
struct Slide {
    id: i64,
    title: String,
    description: String,
    image_path: Option<String>,
    href: String,
}

pub async fn index() -> laravel::Result<Page> {
    let products = catalog::newest_products(5).await?;
    let mut collections = collections::for_homepage().await?;
    let slides = slides(&collections).await?;
    collections.truncate(collections::HOMEPAGE_COLLECTION_LIMIT);
    let stocked_categories = catalog::stocked_categories().await?;
    Ok(inertia::render(
        "Offer/Index",
        props! { slides, products, collections, stockedCategories => stocked_categories, currency => crate::checkout::CURRENCY },
    ))
}

async fn slides(collections: &[collections::Collection]) -> laravel::Result<Vec<Slide>> {
    let collections: HashMap<_, _> = collections
        .iter()
        .map(|collection| (collection.id, collection))
        .collect();
    let targets = db::query!(
        "SELECT s.id, s.title, s.description, p.slug AS product_slug, p.image_path IS NOT NULL AS has_product_image,
                s.collection_id
         FROM offer_slides s
         LEFT JOIN products p ON p.id = s.product_id AND p.is_active
         WHERE s.is_active AND (p.id IS NOT NULL OR s.collection_id IS NOT NULL)
         ORDER BY s.sort_order, s.id"
    )
    .select_as::<SlideTarget>()
    .await?;
    Ok(targets
        .into_iter()
        .filter_map(|target| {
            let (href, image_path) = if let Some(slug) = &target.product_slug {
                let href = format!("/products/{slug}");
                let image = target.has_product_image.then(|| format!("{href}/image"));
                (href, image)
            } else {
                let collection = collections.get(&target.collection_id?)?;
                (
                    format!("/products?sort=recent&collection={}", collection.slug),
                    collection.image_path.clone(),
                )
            };
            Some(Slide {
                id: target.id,
                title: target.title,
                description: target.description,
                image_path,
                href,
            })
        })
        .collect())
}
