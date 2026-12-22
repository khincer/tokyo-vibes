use laravel::auth::Authenticated;
use laravel::axum::http::Uri;
use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia::Page;
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::{InvalidInput, Sometimes, ValidRequest};
use serde::Deserialize;

use super::{admin::require_admin, catalog};
use crate::models::User;

const PRODUCTS_PATH: &str = "/admin/products";

#[derive(Deserialize)]
pub struct ProductPath {
    product_id: i64,
}

#[derive(Deserialize)]
pub struct VariantPath {
    product_id: i64,
    variant_id: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewProduct {
    #[validate(required, max_length(160))]
    name: String,
    #[validate(max_length(4000))]
    description: Option<String>,
    #[validate(required, min_value(0), max_value(100000000))]
    price_cents: i64,
    requires_variant: Option<bool>,
    is_active: Option<bool>,
    #[validate(one_of("shirt", "mug", "sweater", "cap"))]
    category: Option<String>,
    #[validate(bail, max_items(100), distinct)]
    collection_ids: Option<Vec<i64>>,
    #[validate(image, mimes("jpeg", "png", "webp"), max_kilobytes(2048))]
    image: Option<UploadedFile>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PatchProduct {
    #[validate(required, max_length(160))]
    name: Sometimes<String>,
    #[validate(max_length(4000))]
    description: Sometimes<Option<String>>,
    #[validate(required, min_value(0), max_value(100000000))]
    price_cents: Sometimes<i64>,
    requires_variant: Sometimes<bool>,
    is_active: Sometimes<bool>,
    #[validate(required, one_of("shirt", "mug", "sweater", "cap"))]
    category: Sometimes<String>,
    #[validate(bail, max_items(100), distinct)]
    collection_ids: Option<Vec<i64>>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewVariant {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(min_value(0), max_value(10000))]
    sort_order: Option<i32>,
    is_active: Option<bool>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PatchVariant {
    #[validate(required, max_length(120))]
    name: Sometimes<String>,
    #[validate(min_value(0), max_value(10000))]
    sort_order: Sometimes<i32>,
    is_active: Sometimes<bool>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProductImage {
    #[validate(required, image, mimes("jpeg", "png", "webp"), max_kilobytes(2048))]
    image: UploadedFile,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<catalog::CatalogFilters>,
) -> laravel::Result<Page> {
    require_admin(&user)?;
    catalog::product_index("Admin/Products", filters, true).await
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewProduct>,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    let image_path = match &form.image {
        Some(image) => Some(image.store("product-images").await?),
        None => None,
    };
    if let Err(error) = create_product(&form, image_path.as_deref()).await {
        cleanup_image(image_path.as_deref()).await;
        return Err(error);
    }
    Ok(Redirect::to(PRODUCTS_PATH))
}

async fn create_product(form: &NewProduct, image_path: Option<&str>) -> laravel::Result<()> {
    let description = form.description.as_deref().unwrap_or_default();
    let requires_variant = form.requires_variant.unwrap_or(false);
    let is_active = form.is_active.unwrap_or(true);
    let category = form.category.as_deref().unwrap_or("shirt");
    db::transaction(async |tx| {
        for slug in catalog::slug_candidates(&form.name, "product") {
            let id = db::query!(
                tx,
                "INSERT INTO products (name, slug, description, price_cents, requires_variant, is_active, image_path, category)
                 VALUES ({form.name}, {slug}, {description}, {form.price_cents}, {requires_variant}, {is_active}, {image_path}, {category})
                 ON CONFLICT (slug) DO NOTHING RETURNING id"
            )
            .insert_returning_id()
            .await?;
            if let Some(id) = id {
                if let Some(collection_ids) = &form.collection_ids {
                    replace_memberships(tx, id, collection_ids).await?;
                }
                if category == "shirt" {
                    add_shirt_sizes(tx, id).await?;
                }
                return Ok(());
            }
        }
        Err(laravel::abort(500))
    })
    .await
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(path): Params<ProductPath>,
    input: ValidRequest<PatchProduct>,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    let (form, request) = input.into_parts();
    let name = form.name.present().map(String::as_str);
    let description = form
        .description
        .present()
        .map(|description| description.as_deref().unwrap_or(""));
    let price_cents = form.price_cents.present().copied();
    let requires_variant = form.requires_variant.present().copied();
    let is_active = form.is_active.present().copied();
    let category = form.category.present().map(String::as_str);
    let updated = db::transaction(async |tx| {
        let previous = db::query!(
            tx,
            "SELECT category FROM products WHERE id = {path.product_id} FOR UPDATE"
        )
        .scalar::<String>()
        .await?;
        let updated = db::query!(
            tx,
            "UPDATE products SET name = COALESCE({name}, name),
             description = COALESCE({description}, description), price_cents = COALESCE({price_cents}, price_cents),
             requires_variant = COALESCE({requires_variant}, requires_variant),
             is_active = COALESCE({is_active}, is_active), category = COALESCE({category}, category), updated_at = now()
             WHERE id = {path.product_id} AND currency = 'NIO'"
        )
        .update()
        .await?;
        if updated > 0
            && let Some(previous) = &previous
        {
            apply_size_rule(tx, path.product_id, previous, category.unwrap_or(previous)).await?;
        }
        if updated > 0
            && let Some(collection_ids) = &form.collection_ids
        {
            replace_memberships(tx, path.product_id, collection_ids).await?;
        }
        Ok(updated)
    })
    .await?;
    redirect_after_update(updated, &request)
}

/// Shirts always require a size; leaving the category retires the automatic ones.
async fn apply_size_rule(
    tx: &mut db::AnyTransaction<'_>,
    product_id: i64,
    previous: &str,
    category: &str,
) -> laravel::Result<()> {
    if category == "shirt" {
        if previous == "shirt" {
            db::query!(
                tx,
                "UPDATE products SET requires_variant = true WHERE id = {product_id}"
            )
            .update()
            .await?;
        } else {
            add_shirt_sizes(tx, product_id).await?;
        }
    } else if previous == "shirt" {
        db::query!(
            tx,
            "UPDATE product_variants SET is_active = false, updated_at = now()
             WHERE product_id = {product_id} AND name IN ('S', 'M', 'L', 'XL')"
        )
        .update()
        .await?;
        db::query!(
            tx,
            "UPDATE products SET requires_variant = false WHERE id = {product_id}"
        )
        .update()
        .await?;
    }
    Ok(())
}

async fn add_shirt_sizes(tx: &mut db::AnyTransaction<'_>, product_id: i64) -> laravel::Result<()> {
    for (name, sort_order) in [("S", 10), ("M", 20), ("L", 30), ("XL", 40)] {
        db::query!(
            tx,
            "INSERT INTO product_variants (product_id, name, sort_order) VALUES ({product_id}, {name}, {sort_order})
             ON CONFLICT (product_id, name) DO UPDATE SET is_active = true, updated_at = now()"
        )
        .insert()
        .await?;
    }
    db::query!(
        tx,
        "UPDATE products SET requires_variant = true WHERE id = {product_id}"
    )
    .update()
    .await?;
    Ok(())
}

async fn replace_memberships(
    tx: &mut db::AnyTransaction<'_>,
    product_id: i64,
    collection_ids: &[i64],
) -> laravel::Result<()> {
    db::query!(tx, "DELETE FROM collection_products WHERE product_id = {product_id}")
        .delete()
        .await?;
    if !collection_ids.is_empty() {
        let inserted = db::query!(
            tx,
            "INSERT INTO collection_products (product_id, collection_id)
             SELECT {product_id}, id FROM collections WHERE id IN ({...collection_ids})"
        )
        .insert()
        .await?;
        if inserted.rows_affected() != collection_ids.len() as u64 {
            let mut errors = InvalidInput::new();
            errors.add("collection_ids", "One or more selected collections do not exist.");
            return Err(errors.into());
        }
    }
    Ok(())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(path): Params<ProductPath>,
    request: Request,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    let updated = db::query!("UPDATE products SET is_active = false, updated_at = now() WHERE id = {path.product_id}")
        .update()
        .await?;
    redirect_after_update(updated, &request)
}

pub async fn store_variant(
    Authenticated(user): Authenticated<User>,
    Params(path): Params<ProductPath>,
    input: ValidRequest<NewVariant>,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    let (form, request) = input.into_parts();
    let sort_order = form.sort_order.unwrap_or(0);
    let is_active = form.is_active.unwrap_or(true);
    let result = db::query!(
        "INSERT INTO product_variants (product_id, name, sort_order, is_active)
         SELECT id, {form.name}, {sort_order}, {is_active} FROM products WHERE id = {path.product_id}"
    )
    .insert()
    .await;
    redirect_after_update(
        reject_duplicates(result, "name", "This product already has that variant.")?.rows_affected(),
        &request,
    )
}

pub async fn update_variant(
    Authenticated(user): Authenticated<User>,
    Params(path): Params<VariantPath>,
    input: ValidRequest<PatchVariant>,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    let (form, request) = input.into_parts();
    let name = form.name.present().map(String::as_str);
    let sort_order = form.sort_order.present().copied();
    let is_active = form.is_active.present().copied();
    let result = db::query!(
        "UPDATE product_variants SET name = COALESCE({name}, name), sort_order = COALESCE({sort_order}, sort_order),
         is_active = COALESCE({is_active}, is_active), updated_at = now()
         WHERE product_id = {path.product_id} AND id = {path.variant_id}"
    )
    .update()
    .await;
    redirect_after_update(
        reject_duplicates(result, "name", "This product already has that variant.")?,
        &request,
    )
}

pub async fn destroy_variant(
    Authenticated(user): Authenticated<User>,
    Params(path): Params<VariantPath>,
    request: Request,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    let updated = db::query!(
        "UPDATE product_variants SET is_active = false, updated_at = now()
         WHERE product_id = {path.product_id} AND id = {path.variant_id}"
    )
    .update()
    .await?;
    redirect_after_update(updated, &request)
}

pub async fn store_image(
    Authenticated(user): Authenticated<User>,
    Params(path): Params<ProductPath>,
    input: ValidRequest<ProductImage>,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    let (form, request) = input.into_parts();
    let key = form.image.store("product-images").await?;
    match replace_image(path.product_id, Some(&key)).await {
        Ok(previous) => cleanup_image(previous.as_deref()).await,
        Err(error) => {
            cleanup_image(Some(&key)).await;
            return Err(error);
        }
    }
    Ok(redirect_to_products(&request))
}

pub async fn show_image(
    Authenticated(user): Authenticated<User>,
    Params(path): Params<ProductPath>,
) -> laravel::Result<Response> {
    require_admin(&user)?;
    let key = db::query!("SELECT image_path FROM products WHERE id = {path.product_id} AND image_path IS NOT NULL")
        .scalar::<String>()
        .await?
        .or_abort(404)?;
    catalog::image_response(&key, "product-images", "private, no-store").await
}

pub async fn destroy_image(
    Authenticated(user): Authenticated<User>,
    Params(path): Params<ProductPath>,
    request: Request,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    let previous = replace_image(path.product_id, None).await?;
    cleanup_image(previous.as_deref()).await;
    Ok(redirect_to_products(&request))
}

#[derive(db::FromRow)]
struct PreviousImage {
    image_path: Option<String>,
}

async fn replace_image(product_id: i64, key: Option<&str>) -> laravel::Result<Option<String>> {
    let previous = db::query!(
        "WITH previous_image AS (
             SELECT id, image_path FROM products WHERE id = {product_id} FOR UPDATE
         )
         UPDATE products SET image_path = {key}, updated_at = now()
         FROM previous_image WHERE products.id = previous_image.id
         RETURNING previous_image.image_path"
    )
    .use_write_connection()
    .select_one_as::<PreviousImage>()
    .await?
    .or_abort(404)?;
    Ok(previous.image_path)
}

async fn cleanup_image(key: Option<&str>) {
    if let Some(key) = key.filter(|key| key.starts_with("product-images/"))
        && let Err(error) = storage::delete(key).await
    {
        tracing::warn!(%error, "Could not remove a superseded product image");
    }
}

fn redirect_after_update(changed: u64, request: &Request) -> laravel::Result<Redirect> {
    if changed == 0 {
        Err(laravel::abort(404))
    } else {
        Ok(redirect_to_products(request))
    }
}

fn redirect_to_products(request: &Request) -> Redirect {
    let previous = request
        .header("referer")
        .and_then(|value| value.parse::<Uri>().ok())
        .filter(|previous| {
            if previous.path() != PRODUCTS_PATH {
                return false;
            }
            if previous.scheme().is_none() && previous.authority().is_none() {
                return true;
            }
            request
                .origin()
                .parse::<Uri>()
                .is_ok_and(|origin| previous.scheme() == origin.scheme() && previous.authority() == origin.authority())
        });
    Redirect::to(
        previous
            .as_ref()
            .and_then(Uri::path_and_query)
            .map_or(PRODUCTS_PATH, |path| path.as_str()),
    )
}

fn reject_duplicates<T>(result: laravel::Result<T>, field: &str, message: &str) -> laravel::Result<T> {
    match result {
        Err(error) if db::is_unique_violation(&error) => {
            let mut errors = InvalidInput::new();
            errors.add(field, message);
            Err(errors.into())
        }
        result => result,
    }
}
