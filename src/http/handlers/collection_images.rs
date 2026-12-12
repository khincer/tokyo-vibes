use std::hash::{DefaultHasher, Hash, Hasher};

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::storage;
use serde::Deserialize;

use super::{admin::require_admin, catalog, collections::CollectionPath};
use crate::models::User;

pub(super) const DIRECTORY: &str = "collection-images";

#[derive(Deserialize)]
pub struct CollectionSlug {
    slug: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CollectionImage {
    #[validate(required, image, mimes("jpeg", "png", "webp"), max_kilobytes(2048))]
    image: UploadedFile,
}

pub async fn show(Params(path): Params<CollectionSlug>) -> laravel::Result<Response> {
    let key = db::query!(
        "SELECT highlight_image_path FROM collections
         WHERE slug = {path.slug} AND is_active AND highlight_image_path IS NOT NULL"
    )
    .scalar::<String>()
    .await?
    .or_abort(404)?;
    catalog::image_response(&key, DIRECTORY, "no-cache").await
}

pub async fn preview(
    Authenticated(user): Authenticated<User>,
    Params(path): Params<CollectionPath>,
) -> laravel::Result<Response> {
    require_admin(&user)?;
    let key = db::query!(
        "SELECT highlight_image_path FROM collections WHERE id = {path.id} AND highlight_image_path IS NOT NULL"
    )
    .scalar::<String>()
    .await?
    .or_abort(404)?;
    catalog::image_response(&key, DIRECTORY, "private, no-store").await
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(path): Params<CollectionPath>,
    Valid(form): Valid<CollectionImage>,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    let key = form.image.store(DIRECTORY).await?;
    match replace(path.id, Some(&key)).await {
        Ok(previous) => cleanup(previous.as_deref()).await,
        Err(error) => {
            cleanup(Some(&key)).await;
            return Err(error);
        }
    }
    Ok(Redirect::to("/admin/collections"))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(path): Params<CollectionPath>,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    let previous = replace(path.id, None).await?;
    cleanup(previous.as_deref()).await;
    Ok(Redirect::to("/admin/collections"))
}

pub(super) fn preview_url(id: i64, key: &str) -> String {
    let mut version = DefaultHasher::new();
    key.hash(&mut version);
    format!("/admin/collections/{id}/image?v={:x}", version.finish())
}

pub(super) async fn cleanup(key: Option<&str>) {
    if let Some(key) = key.filter(|key| key.starts_with("collection-images/"))
        && let Err(error) = storage::delete(key).await
    {
        tracing::warn!(%error, "Could not remove a superseded collection highlight image");
    }
}

#[derive(db::FromRow)]
struct PreviousImage {
    highlight_image_path: Option<String>,
}

async fn replace(id: i64, key: Option<&str>) -> laravel::Result<Option<String>> {
    let previous = db::query!(
        "WITH previous_image AS (
             SELECT id, highlight_image_path FROM collections WHERE id = {id} FOR UPDATE
         )
         UPDATE collections SET highlight_image_path = {key}
         FROM previous_image WHERE collections.id = previous_image.id
         RETURNING previous_image.highlight_image_path"
    )
    .use_write_connection()
    .select_one_as::<PreviousImage>()
    .await?
    .or_abort(404)?;
    Ok(previous.highlight_image_path)
}
