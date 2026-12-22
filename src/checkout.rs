use laravel::db;
use serde::{Deserialize, Serialize};

pub(crate) const CURRENCY: &str = "NIO";
const MAX_CART_LINES: usize = 30;
const MAX_UNIT_PRICE_CENTS: i64 = 100_000_000;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct CartLine {
    pub product_id: i64,
    pub variant_id: Option<i64>,
    pub quantity: i32,
}

impl CartLine {
    pub fn key(&self) -> String {
        format!("{}-{}", self.product_id, self.variant_id.unwrap_or_default())
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct Offer {
    pub item_key: String,
    pub product_id: i64,
    pub variant_id: Option<i64>,
    pub product_name: String,
    pub variant_name: Option<String>,
    pub unit_price_cents: i64,
    pub quantity: i32,
    pub line_total_cents: i64,
    #[serde(default)]
    pub image_url: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct Review {
    pub key: String,
    pub items: Vec<Offer>,
    pub currency: String,
}

#[derive(db::FromRow)]
struct Product {
    name: String,
    price_cents: i64,
    requires_variant: bool,
    slug: String,
    has_image: bool,
}

#[derive(db::FromRow, Serialize)]
pub(crate) struct Order {
    pub order_number: String,
    pub total_cents: i64,
    pub status: String,
    pub currency: String,
    pub(crate) id: i64,
    pub placed_on: String,
    pub phone_hint: String,
}

#[derive(db::FromRow, Serialize)]
pub(crate) struct Snapshot {
    pub product_name: String,
    pub variant_name: Option<String>,
    pub unit_price_cents: i64,
    pub quantity: i32,
    pub line_total_cents: i64,
    pub image_url: Option<String>,
}

pub(crate) struct Customer<'a> {
    pub name: &'a str,
    pub phone: &'a str,
    pub address: &'a str,
    pub notes: Option<&'a str>,
}

pub(crate) enum Capture {
    Placed(String),
    ReviewRequired,
}

pub(crate) fn add_line(cart: &mut Vec<CartLine>, new: CartLine) -> bool {
    if let Some(existing) = cart.iter_mut().find(|item| item.key() == new.key()) {
        let quantity = existing.quantity + new.quantity;
        if quantity > 99 {
            return false;
        }
        existing.quantity = quantity;
    } else if cart.len() < MAX_CART_LINES {
        cart.push(new);
    } else {
        return false;
    }
    true
}

pub(crate) async fn offer(line: &CartLine) -> laravel::Result<Option<Offer>> {
    let CartLine {
        product_id,
        variant_id,
        quantity,
    } = *line;
    let product = db::query!(
        "SELECT name, price_cents, requires_variant, slug, image_path IS NOT NULL AS has_image FROM products WHERE id = {product_id} AND currency = 'NIO' AND is_active FOR SHARE"
    )
    .select_one_as::<Product>()
    .await?;
    let Some(product) = product else { return Ok(None) };
    if !(0..=MAX_UNIT_PRICE_CENTS).contains(&product.price_cents) {
        return Ok(None);
    }
    let variant_name = match variant_id {
        Some(id) => {
            let variant: Option<String> = db::query!(
                "SELECT name FROM product_variants WHERE id = {id} AND product_id = {product_id} AND is_active FOR SHARE"
            ).scalar().await?;
            let Some(variant) = variant else { return Ok(None) };
            Some(variant)
        }
        None if product.requires_variant => return Ok(None),
        None => None,
    };

    Ok(Some(Offer {
        item_key: line.key(),
        product_id,
        variant_id,
        product_name: product.name,
        variant_name,
        unit_price_cents: product.price_cents,
        quantity,
        line_total_cents: product.price_cents * i64::from(quantity),
        image_url: product.has_image.then(|| format!("/products/{}/image", product.slug)),
    }))
}

pub(crate) async fn offers(cart: &[CartLine]) -> laravel::Result<Vec<Offer>> {
    let mut available = Vec::with_capacity(cart.len());
    for line in cart {
        if let Some(offer) = offer(line).await? {
            available.push(offer);
        }
    }
    Ok(available)
}

pub(crate) async fn capture(
    session: &str,
    key: &str,
    cart: &[CartLine],
    review: Option<&Review>,
    customer: Customer<'_>,
) -> laravel::Result<Capture> {
    let currency = CURRENCY;
    db::transaction(async |_| {
        if let Some(reference) = existing_reference(session, key).await? {
            return Ok(Capture::Placed(reference));
        }

        let Some(review) = review.filter(|review| review.key == key && review.currency == currency) else {
            return Ok(Capture::ReviewRequired);
        };
        if cart.is_empty() {
            return Ok(Capture::ReviewRequired);
        }
        let items = offers(cart).await?;
        if items.len() != cart.len() || items != review.items {
            return Ok(Capture::ReviewRequired);
        }

        let reference = format!("TV-{}", laravel::str::uuid().simple());
        let total = items.iter().map(|item| item.line_total_cents).sum::<i64>();
        let Customer {
            name,
            phone,
            address,
            notes,
        } = customer;
        let id = db::query!(
            "INSERT INTO orders (order_number, checkout_session_id, checkout_key,
                customer_name, customer_phone, delivery_address, notes, currency, total_cents)
             VALUES ({reference}, {session}, {key}, {name}, {phone}, {address}, {notes}, {currency}, {total})
             ON CONFLICT (checkout_session_id, checkout_key) DO NOTHING RETURNING id"
        )
        .insert_returning_id()
        .await?;

        let Some(id) = id else {
            return match existing_reference(session, key).await? {
                Some(reference) => Ok(Capture::Placed(reference)),
                None => Err(laravel::abort(409)),
            };
        };

        for item in items {
            let Offer {
                product_id,
                variant_id,
                product_name,
                variant_name,
                unit_price_cents,
                quantity,
                line_total_cents,
                ..
            } = item;
            db::query!(
                "INSERT INTO order_items (order_id, product_id, variant_id, product_name_snapshot,
                    variant_name_snapshot, unit_price_cents, quantity, line_total_cents)
                 VALUES ({id}, {product_id}, {variant_id}, {product_name}, {variant_name},
                    {unit_price_cents}, {quantity}, {line_total_cents})"
            )
            .insert()
            .await?;
        }
        Ok(Capture::Placed(reference))
    })
    .await
}

/// The reference is an unguessable capability: whoever holds the link may see the order.
pub(crate) async fn shared_order(reference: &str) -> laravel::Result<Option<Order>> {
    db::query!(
        "SELECT id, order_number, total_cents, status, currency,
            TO_CHAR(created_at AT TIME ZONE 'America/Managua', 'DD Mon YYYY') AS placed_on,
            LEFT(customer_phone, 4) AS phone_hint
         FROM orders WHERE order_number = {reference}"
    )
    .select_one_as::<Order>()
    .await
}

pub(crate) async fn snapshots(id: i64) -> laravel::Result<Vec<Snapshot>> {
    db::query!(
        "SELECT item.product_name_snapshot AS product_name, item.variant_name_snapshot AS variant_name,
            item.unit_price_cents, item.quantity, item.line_total_cents,
            CASE WHEN product.is_active AND product.image_path IS NOT NULL
                THEN '/products/' || product.slug || '/image' END AS image_url
         FROM order_items item LEFT JOIN products product ON product.id = item.product_id
         WHERE item.order_id = {id} ORDER BY item.id"
    )
    .select_as::<Snapshot>()
    .await
}

async fn existing_reference(session: &str, key: &str) -> laravel::Result<Option<String>> {
    db::query!("SELECT order_number FROM orders WHERE checkout_session_id = {session} AND checkout_key = {key}")
        .scalar()
        .await
}
