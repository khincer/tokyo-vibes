use laravel::axum::http::Uri;
use laravel::config::Section;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::validation::{Field, RuleError, ValidRequest, ValidationRule};
use serde::Serialize;

use crate::checkout::{self, Capture, CartLine, Customer, Offer, Review};

pub const CHECKOUT_SESSION_KEY: &str = "store.checkout_session_id";
pub(crate) const CART_KEY: &str = "store.cart";
const REVIEW_KEY: &str = "store.checkout_review";
const CART_OVERLAY_URL: &str = "/?cart=1";
const CHECKOUT_OVERLAY_URL: &str = "/?checkout=1";
const PRIVATE_SNAPSHOT_HEADERS: [(&str, &str); 2] = [("cache-control", "private, no-store"), ("vary", "Accept")];

#[derive(Clone, Section)]
pub struct Store {
    #[env("STORE_WHATSAPP_NUMBER")]
    whatsapp_number: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct AddItem {
    #[validate(required, min_value(1))]
    product_id: i64,
    #[serde(default)]
    #[validate(min_value(1))]
    variant_id: Option<i64>,
    #[validate(required, min_value(1), max_value(99))]
    quantity: i32,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateItem {
    #[validate(required, min_value(1), max_value(99))]
    quantity: i32,
}

struct PersonName;

impl ValidationRule for PersonName {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(name) if name.chars().filter(|c| c.is_alphabetic()).count() >= 2 => Ok(()),
            _ => Err(field.reject("Enter your name.")),
        }
    }
}

struct PhoneNumber;

impl ValidationRule for PhoneNumber {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(phone) if is_real_phone_number(phone) => Ok(()),
            _ => Err(field.reject("Enter a valid 8-digit phone number.")),
        }
    }
}

fn is_real_phone_number(phone: &str) -> bool {
    if !phone.chars().all(|c| c.is_ascii_digit() || " -".contains(c)) {
        return false;
    }
    let digits: Vec<u8> = phone.bytes().filter(u8::is_ascii_digit).collect();
    digits.len() == 8
        && !digits.iter().all(|digit| *digit == digits[0])
        && digits != b"12345678"
        && digits != b"87654321"
}

#[laravel::input]
#[validate(anyone)]
pub struct PlaceOrder {
    #[validate(required, min_length(32), max_length(64))]
    checkout_key: String,
    #[validate(required, max_length(120), PersonName)]
    customer_name: String,
    #[validate(required, max_length(40), PhoneNumber)]
    customer_phone: String,
    #[validate(required, min_length(10), max_length(320))]
    delivery_address: String,
    #[serde(default)]
    #[validate(max_length(500))]
    notes: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CartSnapshot {
    items: Vec<Offer>,
    total_cents: i64,
    currency: String,
    unavailable_count: usize,
}

impl CartSnapshot {
    fn new(items: Vec<Offer>, currency: String, unavailable_count: usize) -> Self {
        let total_cents = items.iter().map(|item| item.line_total_cents).sum();
        Self {
            items,
            total_cents,
            currency,
            unavailable_count,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CheckoutSnapshot {
    #[serde(flatten)]
    cart: CartSnapshot,
    checkout_key: Option<String>,
}

pub async fn cart(session: Session, request: Request) -> laravel::Result<Response> {
    if !request.wants_json() {
        return Ok(redirect_to_overlay(&session, CART_OVERLAY_URL));
    }
    let (items, unavailable_count) = current_items(&session).await?;
    let cart = CartSnapshot::new(items, checkout::CURRENCY.to_owned(), unavailable_count);
    Ok(Json(cart).with_headers(PRIVATE_SNAPSHOT_HEADERS))
}

pub async fn add_item(session: Session, input: ValidRequest<AddItem>) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();
    let redirect = cart_redirect(&request);
    let line = CartLine {
        product_id: input.product_id,
        variant_id: input.variant_id,
        quantity: input.quantity,
    };
    if checkout::offer(&line).await?.is_none() {
        let redirect = if wants_overlay(&request) {
            redirect
        } else {
            overlay_redirect(&request, "/cart")
        };
        return Ok(redirect.with("status", "This product or option is not available."));
    }
    let mut cart = cart_lines(&session);
    if !checkout::add_line(&mut cart, line) {
        return Ok(redirect.with("status", "The cart quantity limit has been reached."));
    }
    save_cart(&session, &cart);
    Ok(redirect)
}

pub async fn update_item(
    session: Session,
    Params(key): Params<String>,
    input: ValidRequest<UpdateItem>,
) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();
    let redirect = cart_redirect(&request);
    let mut cart = cart_lines(&session);
    let Some(line) = cart.iter_mut().find(|line| line.key() == key) else {
        return Err(laravel::abort(404));
    };
    line.quantity = input.quantity;
    if checkout::offer(line).await?.is_none() {
        return Ok(redirect.with("status", "This product or option is not available."));
    }
    save_cart(&session, &cart);
    Ok(redirect)
}

pub async fn remove_item(session: Session, Params(key): Params<String>, request: Request) -> Redirect {
    let mut cart = cart_lines(&session);
    cart.retain(|line| line.key() != key);
    save_cart(&session, &cart);
    cart_redirect(&request)
}

pub async fn checkout(session: Session, request: Request) -> laravel::Result<Response> {
    if !request.wants_json() {
        return Ok(redirect_to_overlay(&session, CHECKOUT_OVERLAY_URL));
    }
    let (items, unavailable_count) = current_items(&session).await?;
    let currency = checkout::CURRENCY.to_owned();
    let (items, checkout_key) = if items.is_empty() {
        (items, None)
    } else {
        let review = review_cart(&session, items, currency.clone());
        (review.items, Some(review.key))
    };
    let cart = CartSnapshot::new(items, currency, unavailable_count);
    Ok(Json(CheckoutSnapshot { cart, checkout_key }).with_headers(PRIVATE_SNAPSHOT_HEADERS))
}

pub async fn place_order(session: Session, input: ValidRequest<PlaceOrder>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let Some(session_id) = session.get::<String>(CHECKOUT_SESSION_KEY) else {
        return Ok(checkout_redirect(&request).with("status", "Review your cart before ordering."));
    };
    let review = session.get::<Review>(REVIEW_KEY);
    let cart = cart_lines(&session);
    let customer = Customer {
        name: &form.customer_name,
        phone: &form.customer_phone,
        address: &form.delivery_address,
        notes: form.notes.as_deref().map(str::trim).filter(|notes| !notes.is_empty()),
    };
    match checkout::capture(&session_id, &form.checkout_key, &cart, review.as_ref(), customer).await? {
        Capture::Placed(reference) => {
            if review.is_some_and(|review| review.key == form.checkout_key) {
                session.forget(CART_KEY);
                session.forget(REVIEW_KEY);
            }
            Ok(Redirect::to(confirmation_url(&reference)))
        }
        Capture::ReviewRequired => Ok(checkout_redirect(&request).with(
            "status",
            "Your cart changed. Review the items and total before placing your order.",
        )),
    }
}

pub async fn confirmation(store: Section<Store>, Params(reference): Params<String>) -> laravel::Result<Response> {
    let Some(order) = checkout::shared_order(&reference).await? else {
        return Err(laravel::abort(404));
    };
    let items = checkout::snapshots(order.id).await?;
    let receipt_url = matches!(order.status.as_str(), "confirmed" | "dispatched" | "completed")
        .then(|| format!("/orders/{reference}/receipt.png"));
    let whatsapp_url = (order.status == "pending")
        .then(|| whatsapp_url(store.whatsapp_number.as_deref(), &reference))
        .flatten();

    Ok(inertia::render(
        "Store/Confirmation",
        props! {
            order,
            items,
            whatsAppUrl => whatsapp_url,
            receiptUrl => receipt_url,
        },
    )
    .encrypt_history(true)
    .with_header("cache-control", "private, no-store")
    .with_header("referrer-policy", "no-referrer")
    .with_header("x-robots-tag", "noindex, nofollow")
    .into_response())
}

pub(crate) fn confirmation_url(reference: &str) -> String {
    format!("/orders/{reference}/confirmation")
}

fn review_cart(session: &Session, items: Vec<Offer>, currency: String) -> Review {
    if session.get::<String>(CHECKOUT_SESSION_KEY).is_none() {
        session.put(CHECKOUT_SESSION_KEY, laravel::str::random(48));
    }
    let key = match session.get::<Review>(REVIEW_KEY) {
        Some(review) if review.items == items && review.currency == currency => review.key,
        _ => laravel::str::random(48),
    };
    let review = Review { key, items, currency };
    session.put(REVIEW_KEY, &review);
    review
}

fn redirect_to_overlay(session: &Session, url: &str) -> Response {
    let redirect = Redirect::to(url);
    let redirect = match session.get::<String>("status") {
        Some(status) => redirect.with("status", status),
        None => redirect,
    };
    redirect.with_headers(PRIVATE_SNAPSHOT_HEADERS).into_response()
}

fn cart_redirect(request: &Request) -> Redirect {
    if wants_overlay(request) {
        overlay_redirect(request, CART_OVERLAY_URL)
    } else {
        Redirect::to("/cart")
    }
}

fn checkout_redirect(request: &Request) -> Redirect {
    if wants_overlay(request) {
        overlay_redirect(request, CHECKOUT_OVERLAY_URL)
    } else {
        Redirect::to("/checkout")
    }
}

fn wants_overlay(request: &Request) -> bool {
    request.header("x-store-overlay") == Some("1")
}

fn overlay_redirect(request: &Request, fallback: &str) -> Redirect {
    let previous = request
        .header("referer")
        .and_then(|value| value.parse::<Uri>().ok())
        .filter(|previous| {
            if !is_storefront_path(previous.path()) {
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
            .map_or(fallback, |path| path.as_str()),
    )
}

fn is_storefront_path(path: &str) -> bool {
    let slug =
        |value: &str| !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    match path {
        "/" | "/products" | "/collections" => true,
        _ => {
            path.strip_prefix("/products/").is_some_and(slug)
                || path
                    .strip_prefix("/orders/")
                    .and_then(|path| path.strip_suffix("/confirmation"))
                    .is_some_and(slug)
        }
    }
}

async fn current_items(session: &Session) -> laravel::Result<(Vec<Offer>, usize)> {
    let mut cart = cart_lines(session);
    let items = checkout::offers(&cart).await?;
    let unavailable_count = cart.len() - items.len();
    if unavailable_count > 0 {
        cart.retain(|line| items.iter().any(|item| item.item_key == line.key()));
        save_cart(session, &cart);
    }
    Ok((items, unavailable_count))
}

fn save_cart(session: &Session, cart: &[CartLine]) {
    session.put(CART_KEY, cart);
    session.forget(REVIEW_KEY);
}

fn cart_lines(session: &Session) -> Vec<CartLine> {
    session.get(CART_KEY).unwrap_or_default()
}

fn whatsapp_url(number: Option<&str>, reference: &str) -> Option<String> {
    let number = number?.trim();
    if !(7..=15).contains(&number.len()) || number.starts_with('0') || !number.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    Some(format!("https://wa.me/{number}?text=Order%20{reference}"))
}
