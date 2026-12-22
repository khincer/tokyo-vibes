use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde::{Deserialize, Serialize};

use super::{admin::require_admin, catalog, collection_images};
use crate::models::User;

const COLLECTIONS_PATH: &str = "/admin/collections";
pub(super) const HOMEPAGE_COLLECTION_LIMIT: usize = 3;
const COLLECTION_BACKGROUND_LIMIT: i64 = 3;

#[derive(Serialize)]
pub(super) struct Collection {
    pub(super) id: i64,
    name: String,
    pub(super) slug: String,
    description: String,
    is_active: bool,
    pub(super) image_path: Option<String>,
    background_images: Vec<String>,
    highlight_image_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    product_count: Option<i64>,
}

#[derive(db::FromRow)]
struct CollectionRow {
    id: i64,
    name: String,
    slug: String,
    description: String,
    is_active: bool,
    highlight_image_path: Option<String>,
    #[db(json)]
    product_images: Vec<String>,
    product_count: i64,
}

#[derive(Deserialize)]
pub struct CollectionPath {
    pub(super) id: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewCollection {
    #[validate(required, max_length(160))]
    name: String,
    #[validate(max_length(4000))]
    description: Option<String>,
    is_active: Option<bool>,
    #[validate(image, mimes("jpeg", "png", "webp"), max_kilobytes(2048))]
    image: Option<UploadedFile>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CollectionChanges {
    #[validate(required, max_length(160))]
    name: Sometimes<String>,
    #[validate(max_length(4000))]
    description: Sometimes<Option<String>>,
    is_active: Sometimes<bool>,
}

pub async fn index() -> laravel::Result<Page> {
    let collections = collection_views(false, false, COLLECTION_BACKGROUND_LIMIT).await?;
    Ok(inertia::render("Collections/Index", props! { collections }))
}

pub async fn admin_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    require_admin(&user)?;
    let collections = collection_views(true, false, COLLECTION_BACKGROUND_LIMIT).await?;
    Ok(inertia::render("Admin/Collections", props! { collections }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewCollection>,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    let image = match &form.image {
        Some(image) => Some(image.store(collection_images::DIRECTORY).await?),
        None => None,
    };
    if let Err(error) = create_collection(&form, image.as_deref()).await {
        collection_images::cleanup(image.as_deref()).await;
        return Err(error);
    }
    Ok(Redirect::to(COLLECTIONS_PATH))
}

async fn create_collection(form: &NewCollection, image: Option<&str>) -> laravel::Result<()> {
    let description = form.description.as_deref().unwrap_or_default();
    let is_active = form.is_active.unwrap_or(true);
    for slug in catalog::slug_candidates(&form.name, "collection") {
        let created = db::query!(
            "INSERT INTO collections (name, slug, description, is_active, highlight_image_path)
             VALUES ({form.name}, {slug}, {description}, {is_active}, {image})
             ON CONFLICT (slug) DO NOTHING"
        )
        .insert()
        .await?;
        if created.rows_affected() == 1 {
            return Ok(());
        }
    }
    Err(laravel::abort(500))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(path): Params<CollectionPath>,
    Valid(form): Valid<CollectionChanges>,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    let name = form.name.present().map(String::as_str);
    let description = form.description.present().map(|value| value.as_deref().unwrap_or(""));
    let is_active = form.is_active.present().copied();
    let updated = db::query!(
        "UPDATE collections SET name = COALESCE({name}, name),
         description = COALESCE({description}, description), is_active = COALESCE({is_active}, is_active)
         WHERE id = {path.id}"
    )
    .update()
    .await?;
    collection_updated(updated)
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(path): Params<CollectionPath>,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    let updated = db::query!("UPDATE collections SET is_active = false WHERE id = {path.id}")
        .update()
        .await?;
    collection_updated(updated)
}

pub(super) async fn list(include_inactive: bool) -> laravel::Result<Vec<Collection>> {
    collection_views(include_inactive, false, 1).await
}

pub(super) async fn for_homepage() -> laravel::Result<Vec<Collection>> {
    collection_views(false, true, COLLECTION_BACKGROUND_LIMIT).await
}

async fn collection_views(
    include_inactive: bool,
    homepage: bool,
    image_limit: i64,
) -> laravel::Result<Vec<Collection>> {
    let collection_limit = HOMEPAGE_COLLECTION_LIMIT as i64;
    let rows = db::query!(
        "SELECT c.id, c.name, c.slug, c.description, c.is_active, c.highlight_image_path,
            to_jsonb(ARRAY(
                SELECT '/products/' || p.slug || '/image'
                FROM collection_products cp JOIN products p ON p.id = cp.product_id
                WHERE cp.collection_id = c.id AND p.is_active AND p.image_path IS NOT NULL
                ORDER BY p.created_at DESC, p.id DESC
                LIMIT {image_limit}
            )) AS product_images,
            (SELECT count(*) FROM collection_products cp JOIN products p ON p.id = cp.product_id
                WHERE cp.collection_id = c.id AND p.currency = 'NIO') AS product_count
         FROM collections c
         WHERE ({include_inactive} OR c.is_active)
           AND (NOT {homepage}
             OR c.id IN (SELECT id FROM collections WHERE is_active ORDER BY id DESC LIMIT {collection_limit})
             OR EXISTS (SELECT 1 FROM offer_slides s WHERE s.is_active AND s.collection_id = c.id))
         ORDER BY CASE WHEN {homepage} THEN c.id END DESC, c.name, c.id"
    )
    .select_as::<CollectionRow>()
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| {
            let highlight_image_url = row
                .highlight_image_path
                .as_deref()
                .filter(|_| include_inactive)
                .map(|key| collection_images::preview_url(row.id, key));
            // Cards rotate product photos only; the highlight art belongs to the home banner.
            let background_images = match &highlight_image_url {
                Some(url) => vec![url.clone()],
                None => row.product_images,
            };
            let cover = (!include_inactive && row.highlight_image_path.is_some())
                .then(|| format!("/collections/{}/image", row.slug));
            Collection {
                id: row.id,
                name: row.name,
                slug: row.slug,
                description: row.description,
                is_active: row.is_active,
                image_path: cover.or_else(|| background_images.first().cloned()),
                background_images,
                highlight_image_url,
                product_count: include_inactive.then_some(row.product_count),
            }
        })
        .collect())
}

fn collection_updated(updated: u64) -> laravel::Result<Redirect> {
    if updated == 0 {
        return Err(laravel::abort(404));
    }
    Ok(Redirect::to(COLLECTIONS_PATH))
}
