use laravel::auth::Authenticate;
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{
    admin, admin_catalog, catalog, collection_images, collections, offer, offer_slide_positions, offer_slides,
    receipts, store,
};

pub fn routes(route: &mut Router) {
    route.get("/", offer::index);
    route.permanent_redirect("/offer", "/");
    route.get("/products", catalog::index);
    route.get("/products/{slug}", catalog::show);
    route.get("/products/{slug}/image", catalog::image);
    route.get("/collections", collections::index);
    route.get("/collections/{slug}/image", collection_images::show);
    route.get("/cart", store::cart);
    route.post("/cart/items", store::add_item);
    route.patch("/cart/items/{item_key}", store::update_item);
    route.delete("/cart/items/{item_key}", store::remove_item);
    route.get("/checkout", store::checkout);
    route
        .post("/checkout", store::place_order)
        .middleware(Throttle::per_minute(20).bucket("checkout"));
    route.get("/orders/{order_number}/confirmation", store::confirmation);
    route.get("/orders/{order_number}/receipt.png", receipts::download);
    route
        .get("/receipts/verify", receipts::verify)
        .middleware(Throttle::per_minute(60).bucket("receipt-verify"));

    route.get("/admin/login", admin::show_login);
    route
        .post("/admin/login", admin::login)
        .middleware(Throttle::per_minute(5).bucket("admin-login"));
    route.prefix("/admin").middleware(Authenticate).group(|route| {
        route.get("/", admin::dashboard);
        route.post("/logout", admin::logout);
        route.get("/orders", admin::orders);
        route.get("/orders/{id}", admin::show_order);
        route.post("/orders/{id}/confirm", admin::confirm);
        route.patch("/orders/{id}/status", admin::update_status);
        route.get("/products", admin_catalog::index);
        route.post("/products", admin_catalog::store);
        route.patch("/products/{product_id}", admin_catalog::update);
        route.delete("/products/{product_id}", admin_catalog::destroy);
        route.get("/products/{product_id}/image", admin_catalog::show_image);
        route.post("/products/{product_id}/image", admin_catalog::store_image);
        route.delete("/products/{product_id}/image", admin_catalog::destroy_image);
        route.post("/products/{product_id}/variants", admin_catalog::store_variant);
        route.patch(
            "/products/{product_id}/variants/{variant_id}",
            admin_catalog::update_variant,
        );
        route.delete(
            "/products/{product_id}/variants/{variant_id}",
            admin_catalog::destroy_variant,
        );
        route.get("/collections", collections::admin_index);
        route.post("/collections", collections::store);
        route.patch("/collections/{id}", collections::update);
        route.delete("/collections/{id}", collections::destroy);
        route.get("/collections/{id}/image", collection_images::preview);
        route.post("/collections/{id}/image", collection_images::store);
        route.delete("/collections/{id}/image", collection_images::destroy);
        route.get("/offer", offer_slides::index);
        route.post("/offer/slides", offer_slides::store);
        route.patch("/offer/slides/{id}", offer_slides::update);
        route.delete("/offer/slides/{id}", offer_slides::destroy);
        route.patch("/offer/slides/{id}/position", offer_slide_positions::update);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
