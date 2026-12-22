use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage;
use serde::{Deserialize, Serialize};

use super::collections;

#[derive(Deserialize)]
pub struct ProductSlug {
    slug: String,
}

#[derive(db::FromRow, Serialize)]
struct Product {
    id: i64,
    name: String,
    slug: String,
    description: String,
    price_cents: i64,
    image_path: Option<String>,
    requires_variant: bool,
    is_active: bool,
    category: String,
}

#[derive(db::FromRow, Serialize)]
struct Variant {
    id: i64,
    #[serde(skip)]
    product_id: i64,
    name: String,
    sort_order: i32,
    is_active: bool,
}

#[derive(Serialize)]
pub(super) struct ProductView {
    #[serde(flatten)]
    product: Product,
    variants: Vec<Variant>,
    #[serde(skip_serializing_if = "Option::is_none")]
    collection_ids: Option<Vec<i64>>,
}

pub(super) const CATEGORIES: [&str; 4] = ["shirt", "mug", "sweater", "cap"];

#[laravel::query]
#[derive(Default, Serialize)]
pub struct CatalogFilters {
    #[validate(max_length(160))]
    search: Option<String>,
    #[validate(max_length(160))]
    collection: Option<String>,
    category: Option<String>,
    status: Option<String>,
    sort: Option<String>,
    #[serde(skip_serializing)]
    page: Option<String>,
}

#[derive(Serialize)]
struct Pagination {
    page: u64,
    last_page: u64,
    total: u64,
    from: u64,
    to: u64,
}

#[derive(Serialize)]
struct VisibilityCounts {
    all: u64,
    active: u64,
    inactive: u64,
}

pub async fn index(Query(filters): Query<CatalogFilters>) -> laravel::Result<Page> {
    product_index("Catalog/Index", filters, false).await
}

pub(super) async fn product_index(
    component: &'static str,
    mut filters: CatalogFilters,
    admin: bool,
) -> laravel::Result<Page> {
    filters.search = filters
        .search
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    filters.collection = filters.collection.filter(|value| !value.is_empty());
    filters.category = filters.category.filter(|value| CATEGORIES.contains(&value.as_str()));
    filters.status = filters
        .status
        .filter(|value| admin && matches!(value.as_str(), "active" | "inactive"));
    filters.sort = filters
        .sort
        .filter(|value| matches!(value.as_str(), "recent" | "name"))
        .or_else(|| admin.then(|| "recent".into()));

    let counts = if admin {
        Some(visibility_counts(&mut filters).await?)
    } else {
        None
    };
    let query = product_query(admin, &filters);
    let per_page = if admin { 15 } else { 12 };
    let total = query.clone().count().await?;
    let last_page = total.div_ceil(per_page).max(1);
    let requested = filters.page.as_deref().and_then(|page| page.parse::<u64>().ok());
    let page = requested.unwrap_or(1).clamp(1, last_page);
    let offset = (page - 1) * per_page;
    let rows = query.limit(per_page).offset(offset).get::<Product>().await?;
    let to = offset + rows.len() as u64;
    let from = if rows.is_empty() { 0 } else { offset + 1 };
    let products = product_views(rows, admin).await?;
    let collections = collections::list(admin).await?;
    let pagination = Pagination {
        page,
        last_page,
        total,
        from,
        to,
    };
    Ok(inertia::render(
        component,
        props! { products, currency => crate::checkout::CURRENCY, filters, collections, pagination, counts },
    ))
}

/// Counts for every visibility tab, so the chosen tab must not narrow them.
async fn visibility_counts(filters: &mut CatalogFilters) -> laravel::Result<VisibilityCounts> {
    let status = filters.status.take();
    let query = product_query(true, filters);
    filters.status = status;
    let all = query.clone().count().await?;
    let active = query.filter(col("is_active").eq(true)).count().await?;
    Ok(VisibilityCounts {
        all,
        active,
        inactive: all - active,
    })
}

pub(super) async fn stocked_categories() -> laravel::Result<Vec<String>> {
    let products = product_query(false, &CatalogFilters::default())
        .get::<Product>()
        .await?;
    Ok(CATEGORIES
        .into_iter()
        .filter(|category| products.iter().any(|product| product.category == *category))
        .map(str::to_owned)
        .collect())
}

const SUGGESTION_LIMIT: usize = 5;

#[derive(Serialize)]
struct Suggestions {
    title: String,
    href: String,
    products: Vec<ProductView>,
}

#[derive(db::FromRow)]
struct CollectionName {
    name: String,
    slug: String,
}

/// The newest matches that are not already on the page.
async fn unseen_products(filters: CatalogFilters, seen: &mut Vec<i64>) -> laravel::Result<Vec<ProductView>> {
    let mut rows = product_query(false, &filters)
        .limit((SUGGESTION_LIMIT + seen.len()) as u64)
        .get::<Product>()
        .await?;
    rows.retain(|row| !seen.contains(&row.id));
    rows.truncate(SUGGESTION_LIMIT);
    seen.extend(rows.iter().map(|row| row.id));
    product_views(rows, false).await
}

async fn suggestions(product: &Product) -> laravel::Result<Vec<Suggestions>> {
    let recent = || CatalogFilters {
        sort: Some("recent".into()),
        ..CatalogFilters::default()
    };
    let mut seen = vec![product.id];
    let mut rows = Vec::new();

    let collection = db::query!(
        "SELECT c.name, c.slug FROM collections c
         JOIN collection_products cp ON cp.collection_id = c.id
         WHERE cp.product_id = {product.id} AND c.is_active
         ORDER BY c.id DESC LIMIT 1"
    )
    .select_as::<CollectionName>()
    .await?
    .into_iter()
    .next();
    if let Some(collection) = collection {
        let filters = CatalogFilters {
            collection: Some(collection.slug.clone()),
            ..recent()
        };
        rows.push(Suggestions {
            title: format!("More from {}", collection.name),
            href: format!("/products?sort=recent&collection={}", collection.slug),
            products: unseen_products(filters, &mut seen).await?,
        });
    }

    let filters = CatalogFilters {
        category: Some(product.category.clone()),
        ..recent()
    };
    let mut same_category = Suggestions {
        title: format!("More {}s", product.category),
        href: format!("/products?sort=recent&category={}", product.category),
        products: unseen_products(filters, &mut seen).await?,
    };
    if same_category.products.is_empty() {
        same_category = Suggestions {
            title: "Latest products".into(),
            href: "/products?sort=recent".into(),
            products: unseen_products(recent(), &mut seen).await?,
        };
    }
    rows.push(same_category);
    rows.retain(|row| !row.products.is_empty());
    Ok(rows)
}

pub async fn show(Params(path): Params<ProductSlug>) -> laravel::Result<Page> {
    let product = product_query(false, &CatalogFilters::default())
        .filter(col("slug").eq(path.slug))
        .first::<Product>()
        .await?
        .or_abort(404)?;
    let suggestions = suggestions(&product).await?;
    let product = product_views(vec![product], false).await?.pop().or_abort(404)?;
    Ok(inertia::render(
        "Catalog/Show",
        props! { product, suggestions, currency => crate::checkout::CURRENCY },
    ))
}

pub async fn image(Params(path): Params<ProductSlug>) -> laravel::Result<Response> {
    let path =
        db::query!("SELECT image_path FROM products WHERE slug = {path.slug} AND is_active AND image_path IS NOT NULL")
            .scalar::<String>()
            .await?
            .or_abort(404)?;
    image_response(&path, "product-images", "no-cache").await
}

pub(super) async fn image_response(
    path: &str,
    directory: &str,
    cache_control: &'static str,
) -> laravel::Result<Response> {
    if !path.strip_prefix(directory).is_some_and(|key| key.starts_with('/')) {
        return Err(laravel::abort(404));
    }
    let content_type = match path.rsplit_once('.').map(|(_, extension)| extension) {
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        _ => return Err(laravel::abort(404)),
    };
    let content = match storage::get_with_limit(path, 2 * 1024 * 1024).await {
        Err(error) if error.is::<storage::NotFound>() => return Err(laravel::abort(404)),
        result => result?,
    };
    Ok(content.with_headers([
        ("content-type", content_type),
        ("x-content-type-options", "nosniff"),
        ("cache-control", cache_control),
    ]))
}

pub(super) async fn newest_products(limit: u64) -> laravel::Result<Vec<ProductView>> {
    let filters = CatalogFilters {
        sort: Some("recent".into()),
        ..CatalogFilters::default()
    };
    let rows = product_query(false, &filters).limit(limit).get::<Product>().await?;
    product_views(rows, false).await
}

pub(super) fn slug_candidates(name: &str, fallback: &str) -> impl Iterator<Item = String> {
    let slug = name.ascii().slug();
    let slug = if slug.is_empty() { fallback } else { &slug };
    let slug = slug.take(145).trim_end_matches('-').to_owned();
    (1..).map(move |number| {
        if number == 1 {
            slug.clone()
        } else {
            format!("{slug}-{number}")
        }
    })
}

fn product_query(admin: bool, filters: &CatalogFilters) -> db::Builder {
    let mut query = db::table("products").select([
        "id",
        "name",
        "slug",
        "description",
        "price_cents",
        "image_path",
        "requires_variant",
        "is_active",
        "category",
    ]);
    query = query.filter(col("currency").eq(crate::checkout::CURRENCY));
    if !admin || filters.status.as_deref() == Some("active") {
        query = query.filter(col("is_active").eq(true));
    } else if filters.status.as_deref() == Some("inactive") {
        query = query.filter(col("is_active").eq(false));
    }
    if let Some(category) = &filters.category {
        query = query.filter(col("category").eq(category.as_str()));
    }
    if let Some(search) = &filters.search {
        query = query.filter(db::raw!("strpos(lower(name), lower({search})) > 0"));
    }
    if let Some(collection) = &filters.collection {
        query = query.filter(db::raw!(
            "EXISTS (
                SELECT 1 FROM collection_products cp
                JOIN collections c ON c.id = cp.collection_id
                WHERE cp.product_id = products.id AND c.slug = {collection} AND ({admin} OR c.is_active)
            )"
        ));
    }
    if filters.sort.as_deref() == Some("recent") {
        query.order_by(col("created_at").desc()).order_by(col("id").desc())
    } else {
        query.order_by("name").order_by("id")
    }
}

#[derive(db::FromRow)]
struct Membership {
    product_id: i64,
    collection_id: i64,
}

async fn product_views(products: Vec<Product>, include_inactive: bool) -> laravel::Result<Vec<ProductView>> {
    if products.is_empty() {
        return Ok(Vec::new());
    }

    let ids: Vec<i64> = products.iter().map(|product| product.id).collect();
    let variants = db::query!(
        "SELECT id, product_id, name, sort_order, is_active
         FROM product_variants
         WHERE product_id IN ({...ids}) AND ({include_inactive} OR is_active)
         ORDER BY sort_order, id"
    )
    .select_as::<Variant>()
    .await?;
    let mut variants_by_product = HashMap::<i64, Vec<Variant>>::new();
    for variant in variants {
        variants_by_product.entry(variant.product_id).or_default().push(variant);
    }
    let mut collections_by_product = HashMap::<i64, Vec<i64>>::new();
    if include_inactive {
        let memberships = db::query!(
            "SELECT product_id, collection_id FROM collection_products
             WHERE product_id IN ({...ids}) ORDER BY collection_id"
        )
        .select_as::<Membership>()
        .await?;
        for membership in memberships {
            collections_by_product
                .entry(membership.product_id)
                .or_default()
                .push(membership.collection_id);
        }
    }

    Ok(products
        .into_iter()
        .map(|mut product| {
            product.image_path = product.image_path.map(|key| {
                if include_inactive {
                    let mut version = DefaultHasher::new();
                    key.hash(&mut version);
                    format!("/admin/products/{}/image?v={:x}", product.id, version.finish())
                } else {
                    format!("/products/{}/image", product.slug)
                }
            });
            ProductView {
                variants: variants_by_product.remove(&product.id).unwrap_or_default(),
                collection_ids: include_inactive
                    .then(|| collections_by_product.remove(&product.id).unwrap_or_default()),
                product,
            }
        })
        .collect())
}
