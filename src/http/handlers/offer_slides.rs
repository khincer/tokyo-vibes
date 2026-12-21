use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use super::{admin::require_admin, collections};
use crate::models::User;

const OFFER_PATH: &str = "/admin/offer";

#[derive(db::FromRow, Serialize)]
struct Slide {
    id: i64,
    title: String,
    description: String,
    product_id: Option<i64>,
    collection_id: Option<i64>,
    sort_order: i32,
    is_active: bool,
}

#[derive(db::FromRow, Serialize)]
struct ProductOption {
    id: i64,
    name: String,
    slug: String,
    is_active: bool,
    image_path: Option<String>,
}

#[derive(Deserialize)]
pub struct SlidePath {
    pub(super) id: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SlideInput {
    #[validate(required, max_length(160))]
    title: String,
    #[validate(max_length(1000))]
    description: Option<String>,
    product_id: Option<i64>,
    collection_id: Option<i64>,
    #[validate(min_value(0), max_value(10000))]
    sort_order: Option<i32>,
    is_active: Option<bool>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    require_admin(&user)?;
    let slides = db::query!(
        "SELECT id, title, description, product_id, collection_id, sort_order, is_active
         FROM offer_slides ORDER BY sort_order, id"
    )
    .select_as::<Slide>()
    .await?;
    let products = db::query!(
        "SELECT id, name, slug, is_active,
                CASE WHEN is_active AND image_path IS NOT NULL THEN '/products/' || slug || '/image' END AS image_path
             FROM products WHERE currency = 'NIO' ORDER BY name, id"
    )
    .select_as::<ProductOption>()
    .await?;
    let collections = collections::list(true).await?;
    Ok(inertia::render("Admin/Offer", props! { slides, products, collections }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<SlideInput>,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    validate_target(&form).await?;
    let description = form.description.as_deref().unwrap_or_default();
    let sort_order = form.sort_order.unwrap_or_default();
    let is_active = form.is_active.unwrap_or(true);
    db::query!(
        "INSERT INTO offer_slides (title, description, product_id, collection_id, sort_order, is_active)
         VALUES ({form.title}, {description}, {form.product_id}, {form.collection_id}, {sort_order}, {is_active})"
    )
    .insert()
    .await?;
    Ok(Redirect::to(OFFER_PATH))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(path): Params<SlidePath>,
    Valid(form): Valid<SlideInput>,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    validate_target(&form).await?;
    let description = form.description.as_deref().unwrap_or_default();
    let updated = db::query!(
        "UPDATE offer_slides SET title = {form.title}, description = {description},
         product_id = {form.product_id}, collection_id = {form.collection_id},
         sort_order = COALESCE({form.sort_order}, sort_order), is_active = COALESCE({form.is_active}, is_active)
         WHERE id = {path.id}"
    )
    .update()
    .await?;
    slide_updated(updated)
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(path): Params<SlidePath>,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    let updated = db::query!("DELETE FROM offer_slides WHERE id = {path.id}")
        .delete()
        .await?;
    slide_updated(updated)
}

async fn validate_target(form: &SlideInput) -> laravel::Result<()> {
    let (field, message) = match (form.product_id, form.collection_id) {
        (Some(id), None) => {
            if db::query!("SELECT id FROM products WHERE id = {id} AND currency = 'NIO'")
                .scalar::<i64>()
                .await?
                .is_some()
            {
                return Ok(());
            }
            ("product_id", "The selected product does not exist.")
        }
        (None, Some(id)) => {
            if db::query!("SELECT id FROM collections WHERE id = {id}")
                .scalar::<i64>()
                .await?
                .is_some()
            {
                return Ok(());
            }
            ("collection_id", "The selected collection does not exist.")
        }
        _ => ("product_id", "Choose exactly one product or collection."),
    };
    let mut errors = laravel::validation::InvalidInput::new();
    errors.add(field, message);
    Err(errors.into())
}

fn slide_updated(updated: u64) -> laravel::Result<Redirect> {
    if updated == 0 {
        return Err(laravel::abort(404));
    }
    Ok(Redirect::to(OFFER_PATH))
}
