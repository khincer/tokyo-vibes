use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::checkout::CartLine;
use crate::http::handlers::store::CART_KEY;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let cart_count: i32 = request
            .session()
            .ok()
            .and_then(|session| session.get::<Vec<CartLine>>(CART_KEY))
            .map_or(0, |lines| lines.iter().map(|line| line.quantity).sum());
        Ok(props! {
            cartCount => cart_count,
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
