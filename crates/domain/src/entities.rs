use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

macro_rules! id_type {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
        pub struct $name(pub Uuid);
    };
}

id_type!(AdminUserId);
id_type!(CategoryId);
id_type!(ProductId);
id_type!(ProductVariantId);
id_type!(ProductImageId);
id_type!(InventoryMovementId);
id_type!(OrderId);
id_type!(OrderItemId);
id_type!(OrderStatusHistoryId);
id_type!(SessionId);

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AdminUser {
    pub id: AdminUserId,
    pub name: String,
    pub email: String,
    pub password_hash: String,
    pub role: String,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Category {
    pub id: CategoryId,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Product {
    pub id: ProductId,
    pub category_id: Option<CategoryId>,
    pub name: String,
    pub slug: String,
    pub sku: String,
    pub description: Option<String>,
    pub base_price: i64,
    pub is_active: bool,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProductVariant {
    pub id: ProductVariantId,
    pub product_id: ProductId,
    pub sku: String,
    pub name: String,
    pub attributes: Value,
    pub price_override: Option<i64>,
    pub stock_quantity: i32,
    pub is_active: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProductImage {
    pub id: ProductImageId,
    pub product_id: ProductId,
    pub image_url: String,
    pub alt_text: String,
    pub sort_order: i32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct InventoryMovement {
    pub id: InventoryMovementId,
    pub variant_id: ProductVariantId,
    pub quantity_change: i32,
    pub reason: String,
    pub reference_id: Option<Uuid>,
    pub created_at: OffsetDateTime,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Order {
    pub id: OrderId,
    pub order_number: String,
    pub access_token_hash: String,
    pub idempotency_key: Option<String>,
    pub guest_name: String,
    pub guest_email: String,
    pub guest_phone: Option<String>,
    pub shipping_address: Value,
    pub subtotal: i64,
    pub shipping_fee: i64,
    pub discount_amount: i64,
    pub total: i64,
    pub status: String,
    pub payment_status: String,
    pub payment_method: Option<String>,
    pub payment_deadline: Option<OffsetDateTime>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct OrderItem {
    pub id: OrderItemId,
    pub order_id: OrderId,
    pub variant_id: Option<ProductVariantId>,
    pub product_name_snapshot: String,
    pub variant_name_snapshot: Option<String>,
    pub sku_snapshot: String,
    pub unit_price: i64,
    pub quantity: i32,
    pub line_total: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct OrderStatusHistory {
    pub id: OrderStatusHistoryId,
    pub order_id: OrderId,
    pub actor_admin_id: Option<AdminUserId>,
    pub previous_status: Option<String>,
    pub new_status: String,
    pub notes: Option<String>,
    pub created_at: OffsetDateTime,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Session {
    pub id: SessionId,
    pub admin_user_id: AdminUserId,
    pub expires_at: OffsetDateTime,
    pub session_data: Value,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct StoreSetting {
    pub key: String,
    pub value: Value,
    pub updated_at: OffsetDateTime,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Banner {
    pub id: Uuid,
    pub title: String,
    pub subtitle: Option<String>,
    pub image_url: String,
    pub link_url: Option<String>,
    pub sort_order: i32,
    pub is_active: bool,
    pub starts_at: Option<OffsetDateTime>,
    pub ends_at: Option<OffsetDateTime>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ContentPage {
    pub id: Uuid,
    pub slug: String,
    pub title: String,
    pub body: String,
    pub is_published: bool,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}
