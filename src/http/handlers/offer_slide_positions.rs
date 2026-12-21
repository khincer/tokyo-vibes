use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;

use super::{admin::require_admin, offer_slides::SlidePath};
use crate::models::User;

#[derive(db::FromRow)]
struct SlideId {
    id: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Move {
    #[validate(required, one_of("up", "down"))]
    direction: String,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(path): Params<SlidePath>,
    Valid(form): Valid<Move>,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    let found = db::transaction(async |tx| {
        let mut ids: Vec<SlideId> = db::query!(tx, "SELECT id FROM offer_slides ORDER BY sort_order, id FOR UPDATE")
            .select_as::<SlideId>()
            .await?;
        let Some(from) = ids.iter().position(|slide| slide.id == path.id) else {
            return Ok(false);
        };
        let to = if form.direction == "up" {
            from.checked_sub(1)
        } else {
            Some(from + 1).filter(|to| *to < ids.len())
        };
        let Some(to) = to else {
            return Ok(true);
        };
        ids.swap(from, to);
        for (position, slide) in (1_i32..).zip(ids) {
            db::query!(
                tx,
                "UPDATE offer_slides SET sort_order = {position} WHERE id = {slide.id}"
            )
            .update()
            .await?;
        }
        Ok(true)
    })
    .await?;
    if !found {
        return Err(laravel::abort(404));
    }
    Ok(Redirect::to("/admin/offer"))
}
