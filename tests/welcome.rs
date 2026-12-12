use laravel::testing::prelude::*;

#[laravel::test]
async fn the_homepage_shows_offers_and_old_offer_links_still_work(app: Application) {
    app.get("/").await.assert_ok().assert_inertia().component("Offer/Index");
    app.get("/offer").await.assert_redirect_to("/");
}
