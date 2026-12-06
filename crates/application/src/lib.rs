//! Catalog use cases and repository ports.

use argon2::{Argon2, PasswordHash, PasswordVerifier};
use async_trait::async_trait;
use domain::{AdminPrincipal, AdminRole, LoginRequest};
use domain::{
    Cart, CartItem, CheckoutRequest, CheckoutResult, InventoryReservation, ProductVariantId,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use thiserror::Error;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct AdminAuthRecord {
    pub id: Uuid,
    pub password_hash: String,
    pub role: AdminRole,
}
#[derive(Clone, Debug)]
pub struct SessionRecord {
    pub principal: AdminPrincipal,
    pub csrf_token_hash: String,
    pub expires_at: OffsetDateTime,
}

#[async_trait]
pub trait AuthRepository: Send + Sync {
    async fn find_admin_by_email(&self, email: &str) -> Result<Option<AdminAuthRecord>, String>;
    async fn create_session(
        &self,
        admin_id: Uuid,
        token_hash: &str,
        csrf_token_hash: &str,
        expires_at: OffsetDateTime,
    ) -> Result<(), String>;
    async fn find_session(&self, token_hash: &str) -> Result<Option<SessionRecord>, String>;
    async fn invalidate_session(&self, token_hash: &str) -> Result<(), String>;
    async fn audit(
        &self,
        admin_id: Option<Uuid>,
        event: &str,
        ip: Option<&str>,
        user_agent: Option<&str>,
    ) -> Result<(), String>;
}

#[derive(Debug, Error)]
pub enum AuthenticationError {
    #[error("kredensial tidak valid")]
    InvalidCredentials,
    #[error("permintaan tidak valid")]
    InvalidRequest,
    #[error("layanan autentikasi gagal")]
    Failed,
}

#[derive(Clone, Debug)]
pub struct AuthenticatedSession {
    pub principal: AdminPrincipal,
    pub session_token: String,
    pub csrf_token: String,
    pub expires_at: OffsetDateTime,
}

pub struct AuthenticateAdmin<R> {
    repository: R,
}
impl<R: AuthRepository> AuthenticateAdmin<R> {
    pub const fn new(repository: R) -> Self {
        Self { repository }
    }
    pub async fn execute(
        &self,
        request: LoginRequest,
        now: OffsetDateTime,
        ip: Option<&str>,
        user_agent: Option<&str>,
    ) -> Result<AuthenticatedSession, AuthenticationError> {
        if !request.is_valid() {
            return Err(AuthenticationError::InvalidRequest);
        }
        let record = self
            .repository
            .find_admin_by_email(request.email.trim())
            .await
            .map_err(|_| AuthenticationError::Failed)?;
        let Some(record) = record else {
            let _ = self
                .repository
                .audit(None, "login_failure", ip, user_agent)
                .await;
            return Err(AuthenticationError::InvalidCredentials);
        };
        let parsed = PasswordHash::new(&record.password_hash)
            .map_err(|_| AuthenticationError::InvalidCredentials)?;
        if Argon2::default()
            .verify_password(request.password.as_bytes(), &parsed)
            .is_err()
        {
            let _ = self
                .repository
                .audit(Some(record.id), "login_failure", ip, user_agent)
                .await;
            return Err(AuthenticationError::InvalidCredentials);
        }
        let session_token = Uuid::new_v4().to_string();
        let csrf_token = Uuid::new_v4().to_string();
        let expires_at = now + time::Duration::hours(8);
        self.repository
            .create_session(
                record.id,
                &hex_hash(&session_token),
                &hex_hash(&csrf_token),
                expires_at,
            )
            .await
            .map_err(|_| AuthenticationError::Failed)?;
        self.repository
            .audit(Some(record.id), "login_success", ip, user_agent)
            .await
            .map_err(|_| AuthenticationError::Failed)?;
        Ok(AuthenticatedSession {
            principal: AdminPrincipal {
                id: record.id,
                role: record.role,
            },
            session_token,
            csrf_token,
            expires_at,
        })
    }
}

pub fn hex_hash(value: &str) -> String {
    format!("{:x}", Sha256::digest(value.as_bytes()))
}

#[async_trait]
pub trait AdminCatalogRepository: Send + Sync {
    async fn create_product(&self, input: &domain::ProductInput) -> Result<Uuid, String>;
    async fn update_product(&self, id: Uuid, input: &domain::ProductInput) -> Result<bool, String>;
    async fn set_product_active(&self, id: Uuid, active: bool) -> Result<bool, String>;
    async fn create_variant(&self, input: &domain::VariantInput) -> Result<Uuid, String>;
    async fn adjust_inventory(
        &self,
        admin_id: Uuid,
        input: &domain::InventoryAdjustment,
    ) -> Result<i32, String>;
    async fn create_category(&self, input: &domain::CategoryInput) -> Result<Uuid, String>;
    async fn set_category_active(&self, id: Uuid, active: bool) -> Result<bool, String>;
}

#[derive(Debug, Error)]
pub enum AdminCatalogError {
    #[error("data tidak valid")]
    InvalidInput,
    #[error("stok tidak mencukupi")]
    InsufficientStock,
    #[error("operasi katalog gagal")]
    Failed,
}

pub struct CreateProduct<R>(pub R);
impl<R: AdminCatalogRepository> CreateProduct<R> {
    pub async fn execute(&self, input: domain::ProductInput) -> Result<Uuid, AdminCatalogError> {
        if !input.validate() {
            return Err(AdminCatalogError::InvalidInput);
        }
        self.0
            .create_product(&input)
            .await
            .map_err(|_| AdminCatalogError::Failed)
    }
}
pub struct UpdateProduct<R>(pub R);
impl<R: AdminCatalogRepository> UpdateProduct<R> {
    pub async fn execute(
        &self,
        id: Uuid,
        input: domain::ProductInput,
    ) -> Result<bool, AdminCatalogError> {
        if !input.validate() {
            return Err(AdminCatalogError::InvalidInput);
        }
        self.0
            .update_product(id, &input)
            .await
            .map_err(|_| AdminCatalogError::Failed)
    }
}
pub struct AdjustInventory<R>(pub R);
impl<R: AdminCatalogRepository> AdjustInventory<R> {
    pub async fn execute(
        &self,
        admin_id: Uuid,
        input: domain::InventoryAdjustment,
    ) -> Result<i32, AdminCatalogError> {
        if !input.validate() {
            return Err(AdminCatalogError::InvalidInput);
        }
        self.0
            .adjust_inventory(admin_id, &input)
            .await
            .map_err(|error| {
                if error == "insufficient_stock" {
                    AdminCatalogError::InsufficientStock
                } else {
                    AdminCatalogError::Failed
                }
            })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OrderTransitionResult {
    Applied,
    AlreadyApplied,
}
#[async_trait]
pub trait AdminOrderRepository: Send + Sync {
    async fn transition_order(
        &self,
        admin_id: Uuid,
        order_id: Uuid,
        target: domain::AdminOrderStatus,
        note: Option<&str>,
    ) -> Result<OrderTransitionResult, String>;
    async fn update_tracking(
        &self,
        admin_id: Uuid,
        order_id: Uuid,
        tracking: &domain::TrackingUpdate,
    ) -> Result<bool, String>;
}
pub struct OrderStateMachine<R>(pub R);
impl<R: AdminOrderRepository> OrderStateMachine<R> {
    pub async fn transition(
        &self,
        admin_id: Uuid,
        order_id: Uuid,
        target: domain::AdminOrderStatus,
        note: Option<String>,
    ) -> Result<OrderTransitionResult, String> {
        self.0
            .transition_order(admin_id, order_id, target, note.as_deref())
            .await
    }
}
pub struct ConfirmManualPayment<R>(pub R);
impl<R: AdminOrderRepository> ConfirmManualPayment<R> {
    pub async fn execute(
        &self,
        admin_id: Uuid,
        id: Uuid,
        note: Option<String>,
    ) -> Result<OrderTransitionResult, String> {
        self.0
            .transition_order(
                admin_id,
                id,
                domain::AdminOrderStatus::Paid,
                note.as_deref(),
            )
            .await
    }
}
pub struct StartOrderProcessing<R>(pub R);
impl<R: AdminOrderRepository> StartOrderProcessing<R> {
    pub async fn execute(&self, admin_id: Uuid, id: Uuid) -> Result<OrderTransitionResult, String> {
        self.0
            .transition_order(admin_id, id, domain::AdminOrderStatus::Processing, None)
            .await
    }
}
pub struct MarkOrderShipped<R>(pub R);
impl<R: AdminOrderRepository> MarkOrderShipped<R> {
    pub async fn execute(
        &self,
        admin_id: Uuid,
        id: Uuid,
        note: Option<String>,
    ) -> Result<OrderTransitionResult, String> {
        self.0
            .transition_order(
                admin_id,
                id,
                domain::AdminOrderStatus::Shipped,
                note.as_deref(),
            )
            .await
    }
}
pub struct CompleteOrder<R>(pub R);
impl<R: AdminOrderRepository> CompleteOrder<R> {
    pub async fn execute(&self, admin_id: Uuid, id: Uuid) -> Result<OrderTransitionResult, String> {
        self.0
            .transition_order(admin_id, id, domain::AdminOrderStatus::Completed, None)
            .await
    }
}
pub struct CancelAdminOrder<R>(pub R);
impl<R: AdminOrderRepository> CancelAdminOrder<R> {
    pub async fn execute(
        &self,
        admin_id: Uuid,
        id: Uuid,
        note: Option<String>,
    ) -> Result<OrderTransitionResult, String> {
        self.0
            .transition_order(
                admin_id,
                id,
                domain::AdminOrderStatus::Cancelled,
                note.as_deref(),
            )
            .await
    }
}
pub struct UpdateTrackingNumber<R>(pub R);
impl<R: AdminOrderRepository> UpdateTrackingNumber<R> {
    pub async fn execute(
        &self,
        admin_id: Uuid,
        id: Uuid,
        input: domain::TrackingUpdate,
    ) -> Result<bool, String> {
        if input.courier_name.trim().is_empty()
            || input.courier_name.len() > 160
            || input.tracking_number.trim().is_empty()
            || input.tracking_number.len() > 160
        {
            return Err("invalid_tracking".to_owned());
        }
        self.0.update_tracking(admin_id, id, &input).await
    }
}

#[async_trait]
pub trait CmsRepository: Send + Sync {
    async fn get_settings(&self) -> Result<serde_json::Value, String>;
    async fn update_settings(
        &self,
        admin_id: Uuid,
        input: &domain::StoreSettingsInput,
    ) -> Result<(), String>;
    async fn manage_banner(
        &self,
        admin_id: Uuid,
        input: &domain::BannerInput,
    ) -> Result<Uuid, String>;
    async fn manage_content_page(
        &self,
        admin_id: Uuid,
        input: &domain::ContentPageInput,
    ) -> Result<Uuid, String>;
    async fn set_featured_product(
        &self,
        admin_id: Uuid,
        input: &domain::FeaturedProductInput,
    ) -> Result<(), String>;
    async fn get_featured_products(&self) -> Result<Vec<Uuid>, String>;
    async fn get_content_page(&self, slug: &str) -> Result<Option<(String, String)>, String>;
}
pub struct GetStoreSettings<R>(pub R);
impl<R: CmsRepository> GetStoreSettings<R> {
    pub async fn execute(&self) -> Result<serde_json::Value, String> {
        self.0.get_settings().await
    }
}
pub struct UpdateStoreSettings<R>(pub R);
impl<R: CmsRepository> UpdateStoreSettings<R> {
    pub async fn execute(
        &self,
        admin_id: Uuid,
        input: domain::StoreSettingsInput,
    ) -> Result<(), String> {
        if !input.validate() {
            return Err("invalid_settings".to_owned());
        }
        self.0.update_settings(admin_id, &input).await
    }
}
pub struct ManageBanner<R>(pub R);
impl<R: CmsRepository> ManageBanner<R> {
    pub async fn execute(
        &self,
        admin_id: Uuid,
        input: domain::BannerInput,
    ) -> Result<Uuid, String> {
        if !input.validate() {
            return Err("invalid_banner".to_owned());
        }
        self.0.manage_banner(admin_id, &input).await
    }
}
pub struct ManageContentPage<R>(pub R);
impl<R: CmsRepository> ManageContentPage<R> {
    pub async fn execute(
        &self,
        admin_id: Uuid,
        input: domain::ContentPageInput,
    ) -> Result<Uuid, String> {
        if !input.validate() {
            return Err("invalid_content".to_owned());
        }
        self.0.manage_content_page(admin_id, &input).await
    }
}
pub struct GetFeaturedProducts<R>(pub R);
impl<R: CmsRepository> GetFeaturedProducts<R> {
    pub async fn execute(&self) -> Result<Vec<Uuid>, String> {
        self.0.get_featured_products().await
    }
}

#[cfg(test)]
mod auth_tests {
    use super::*;
    use argon2::{
        Argon2,
        password_hash::{PasswordHasher, SaltString, rand_core::OsRng},
    };
    use std::sync::{Arc, Mutex};
    struct Repo {
        hash: String,
        created: Arc<Mutex<bool>>,
    }
    #[async_trait]
    impl AuthRepository for Repo {
        async fn find_admin_by_email(&self, _: &str) -> Result<Option<AdminAuthRecord>, String> {
            Ok(Some(AdminAuthRecord {
                id: Uuid::nil(),
                password_hash: self.hash.clone(),
                role: AdminRole::Admin,
            }))
        }
        async fn create_session(
            &self,
            _: Uuid,
            _: &str,
            _: &str,
            _: OffsetDateTime,
        ) -> Result<(), String> {
            *self.created.lock().map_err(|_| "lock".to_owned())? = true;
            Ok(())
        }
        async fn find_session(&self, _: &str) -> Result<Option<SessionRecord>, String> {
            Ok(None)
        }
        async fn invalidate_session(&self, _: &str) -> Result<(), String> {
            Ok(())
        }
        async fn audit(
            &self,
            _: Option<Uuid>,
            _: &str,
            _: Option<&str>,
            _: Option<&str>,
        ) -> Result<(), String> {
            Ok(())
        }
    }
    #[tokio::test]
    async fn successful_login_creates_rotated_session() {
        let salt = SaltString::generate(&mut OsRng);
        let hash = Argon2::default()
            .hash_password(b"password-valid-123", &salt)
            .expect("test hash")
            .to_string();
        let created = Arc::new(Mutex::new(false));
        let service = AuthenticateAdmin::new(Repo {
            hash,
            created: Arc::clone(&created),
        });
        let result = service
            .execute(
                LoginRequest {
                    email: "admin@example.com".to_owned(),
                    password: "password-valid-123".to_owned(),
                },
                OffsetDateTime::now_utc(),
                None,
                None,
            )
            .await;
        assert!(result.is_ok());
        assert!(*created.lock().expect("test lock"));
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct ProductQuery {
    pub search: Option<String>,
    pub category_slug: Option<String>,
    pub min_price: Option<i64>,
    pub max_price: Option<i64>,
    pub available_only: bool,
    pub sort: ProductSort,
    pub page: u32,
    pub per_page: u32,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
pub enum ProductSort {
    PriceAsc,
    PriceDesc,
    #[default]
    Newest,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProductSummary {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub sku: String,
    pub category_name: Option<String>,
    pub description: Option<String>,
    pub price_idr: i64,
    pub image_url: Option<String>,
    pub is_available: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProductVariantView {
    pub id: String,
    pub sku: String,
    pub name: String,
    pub attributes: Value,
    pub price_idr: i64,
    pub stock_quantity: i32,
    pub is_available: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProductImageView {
    pub image_url: String,
    pub alt_text: String,
    pub sort_order: i32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProductDetail {
    pub summary: ProductSummary,
    pub images: Vec<ProductImageView>,
    pub variants: Vec<ProductVariantView>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CategoryView {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProductPage {
    pub items: Vec<ProductSummary>,
    pub page: u32,
    pub per_page: u32,
    pub total_items: u64,
    pub total_pages: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CartQuoteItem {
    pub variant_id: ProductVariantId,
    pub product_name: String,
    pub variant_name: String,
    pub sku: String,
    pub unit_price_idr: i64,
    pub quantity: i32,
    pub line_total_idr: i64,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub enum CartIssueKind {
    Unavailable,
    InsufficientStock,
    PriceChanged,
    InvalidQuantity,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CartQuoteIssue {
    pub variant_id: ProductVariantId,
    pub kind: CartIssueKind,
    pub current_price_idr: Option<i64>,
    pub available_quantity: Option<i32>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct CartQuote {
    pub items: Vec<CartQuoteItem>,
    pub issues: Vec<CartQuoteIssue>,
    pub subtotal_idr: i64,
    pub item_count: i32,
}

#[derive(Clone, Debug)]
pub struct CartVariant {
    pub variant_id: ProductVariantId,
    pub product_name: String,
    pub variant_name: String,
    pub sku: String,
    pub price_idr: i64,
    pub stock_quantity: i32,
    pub is_active: bool,
}

#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("nomor halaman harus lebih besar dari nol")]
    InvalidPage,
    #[error("jumlah produk per halaman harus antara 1 dan 48")]
    InvalidPerPage,
    #[error("rentang harga tidak valid")]
    InvalidPriceRange,
    #[error("parameter pencarian terlalu panjang")]
    SearchTooLong,
    #[error("slug kategori tidak valid")]
    InvalidCategorySlug,
    #[error("kesalahan repository: {0}")]
    Repository(String),
}

#[async_trait]
pub trait CatalogRepository: Send + Sync {
    async fn list_products(&self, query: &ProductQuery) -> Result<ProductPage, String>;
    async fn get_product_by_slug(&self, slug: &str) -> Result<Option<ProductDetail>, String>;
    async fn list_categories(&self) -> Result<Vec<CategoryView>, String>;
}

#[async_trait]
pub trait CartQuoteRepository: Send + Sync {
    async fn get_cart_variants(&self, ids: &[ProductVariantId])
    -> Result<Vec<CartVariant>, String>;
}

#[derive(Debug, thiserror::Error)]
pub enum CheckoutError {
    #[error("data checkout tidak valid")]
    InvalidRequest,
    #[error("stok tidak mencukupi")]
    InsufficientStock,
    #[error("checkout gagal")]
    Failed,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PrivateOrderReceipt {
    pub order_number: String,
    pub status: String,
    pub payment_status: String,
    pub total_idr: i64,
    pub payment_deadline: Option<String>,
}

#[async_trait]
pub trait CheckoutRepository: Send + Sync {
    async fn create_order_atomic(
        &self,
        request: &CheckoutRequest,
    ) -> Result<CheckoutResult, String>;
    async fn cancel_order_with_token(
        &self,
        order_number: &str,
        access_token_hash: &str,
    ) -> Result<bool, String>;
    async fn release_expired_orders(&self) -> Result<u64, String>;
}

#[async_trait]
pub trait OrderAccessRepository: Send + Sync {
    async fn find_private_order(
        &self,
        order_number: &str,
        access_token_hash: &str,
    ) -> Result<Option<PrivateOrderReceipt>, String>;
}

pub struct GetPrivateOrder<R> {
    repository: R,
}

impl<R> GetPrivateOrder<R>
where
    R: OrderAccessRepository,
{
    pub const fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        order_number: &str,
        access_token_hash: &str,
    ) -> Result<Option<PrivateOrderReceipt>, CheckoutError> {
        if order_number.is_empty() || access_token_hash.len() != 64 {
            return Ok(None);
        }
        self.repository
            .find_private_order(order_number, access_token_hash)
            .await
            .map_err(|_| CheckoutError::Failed)
    }
}

pub struct ValidateCheckout;

impl ValidateCheckout {
    pub fn execute(request: &CheckoutRequest) -> Result<(), CheckoutError> {
        request
            .validate()
            .map_err(|_| CheckoutError::InvalidRequest)
    }
}

pub struct CreateOrder<R> {
    repository: R,
}

impl<R> CreateOrder<R>
where
    R: CheckoutRepository,
{
    pub const fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, request: CheckoutRequest) -> Result<CheckoutResult, CheckoutError> {
        ValidateCheckout::execute(&request)?;
        ReserveInventory::execute(&request.cart)?;
        self.repository
            .create_order_atomic(&request)
            .await
            .map_err(|_| CheckoutError::Failed)
    }
}

pub struct QuoteOrder<R> {
    quote_cart: QuoteCart<R>,
}

impl<R> QuoteOrder<R>
where
    R: CartQuoteRepository,
{
    pub const fn new(repository: R) -> Self {
        Self {
            quote_cart: QuoteCart::new(repository),
        }
    }

    pub async fn execute(&self, cart: Cart) -> Result<CartQuote, CheckoutError> {
        self.quote_cart
            .execute(cart)
            .await
            .map_err(|_| CheckoutError::Failed)
    }
}

pub struct CancelOrder<R> {
    repository: R,
}

impl<R> CancelOrder<R>
where
    R: CheckoutRepository,
{
    pub const fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        order_number: &str,
        access_token_hash: &str,
    ) -> Result<bool, CheckoutError> {
        self.repository
            .cancel_order_with_token(order_number, access_token_hash)
            .await
            .map_err(|_| CheckoutError::Failed)
    }
}

pub struct ReleaseInventory<R> {
    repository: R,
}

impl<R> ReleaseInventory<R>
where
    R: CheckoutRepository,
{
    pub const fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute_expired(&self) -> Result<u64, CheckoutError> {
        self.repository
            .release_expired_orders()
            .await
            .map_err(|_| CheckoutError::Failed)
    }
}

pub struct ReserveInventory;

impl ReserveInventory {
    pub fn execute(cart: &Cart) -> Result<Vec<InventoryReservation>, CheckoutError> {
        let mut reservations: Vec<InventoryReservation> = Vec::new();
        for item in &cart.items {
            if !(1..=domain::MAX_CART_QUANTITY).contains(&item.quantity) {
                return Err(CheckoutError::InvalidRequest);
            }
            if let Some(existing) = reservations
                .iter_mut()
                .find(|reservation| reservation.variant_id == item.variant_id)
            {
                existing.quantity = existing
                    .quantity
                    .checked_add(item.quantity)
                    .ok_or(CheckoutError::InvalidRequest)?;
            } else {
                reservations.push(InventoryReservation {
                    variant_id: item.variant_id,
                    quantity: item.quantity,
                });
            }
        }
        Ok(reservations)
    }
}

pub struct QuoteCart<R> {
    repository: R,
}

impl<R> QuoteCart<R>
where
    R: CartQuoteRepository,
{
    pub const fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, cart: Cart) -> Result<CartQuote, String> {
        let mut normalized = Vec::<CartItem>::new();
        for item in cart.items {
            if let Some(existing) = normalized
                .iter_mut()
                .find(|existing| existing.variant_id == item.variant_id)
            {
                existing.quantity = existing.quantity.saturating_add(item.quantity);
                existing.last_seen_price_idr = item.last_seen_price_idr;
            } else {
                normalized.push(item);
            }
        }
        let ids = normalized
            .iter()
            .map(|item| item.variant_id)
            .collect::<Vec<_>>();
        let variants = self.repository.get_cart_variants(&ids).await?;
        let mut quote = CartQuote::default();
        for item in normalized {
            if !(1..=domain::MAX_CART_QUANTITY).contains(&item.quantity) {
                quote.issues.push(CartQuoteIssue {
                    variant_id: item.variant_id,
                    kind: CartIssueKind::InvalidQuantity,
                    current_price_idr: None,
                    available_quantity: None,
                });
                continue;
            }
            let Some(variant) = variants
                .iter()
                .find(|variant| variant.variant_id == item.variant_id)
            else {
                quote.issues.push(CartQuoteIssue {
                    variant_id: item.variant_id,
                    kind: CartIssueKind::Unavailable,
                    current_price_idr: None,
                    available_quantity: None,
                });
                continue;
            };
            if !variant.is_active {
                quote.issues.push(CartQuoteIssue {
                    variant_id: item.variant_id,
                    kind: CartIssueKind::Unavailable,
                    current_price_idr: Some(variant.price_idr),
                    available_quantity: Some(variant.stock_quantity),
                });
                continue;
            }
            if variant.stock_quantity < item.quantity {
                quote.issues.push(CartQuoteIssue {
                    variant_id: item.variant_id,
                    kind: CartIssueKind::InsufficientStock,
                    current_price_idr: Some(variant.price_idr),
                    available_quantity: Some(variant.stock_quantity),
                });
                continue;
            }
            if item
                .last_seen_price_idr
                .is_some_and(|price| price != variant.price_idr)
            {
                quote.issues.push(CartQuoteIssue {
                    variant_id: item.variant_id,
                    kind: CartIssueKind::PriceChanged,
                    current_price_idr: Some(variant.price_idr),
                    available_quantity: Some(variant.stock_quantity),
                });
            }
            let line_total_idr = variant
                .price_idr
                .checked_mul(i64::from(item.quantity))
                .ok_or_else(|| "total harga terlalu besar".to_owned())?;
            quote.subtotal_idr = quote
                .subtotal_idr
                .checked_add(line_total_idr)
                .ok_or_else(|| "subtotal terlalu besar".to_owned())?;
            quote.item_count = quote.item_count.saturating_add(item.quantity);
            quote.items.push(CartQuoteItem {
                variant_id: item.variant_id,
                product_name: variant.product_name.clone(),
                variant_name: variant.variant_name.clone(),
                sku: variant.sku.clone(),
                unit_price_idr: variant.price_idr,
                quantity: item.quantity,
                line_total_idr,
            });
        }
        Ok(quote)
    }
}

pub struct ListProducts<R> {
    repository: R,
}

impl<R> ListProducts<R>
where
    R: CatalogRepository,
{
    pub const fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, mut query: ProductQuery) -> Result<ProductPage, CatalogError> {
        normalize_query(&mut query)?;
        self.repository
            .list_products(&query)
            .await
            .map_err(CatalogError::Repository)
    }
}

pub struct SearchProducts<R> {
    repository: R,
}

impl<R> SearchProducts<R>
where
    R: CatalogRepository,
{
    pub const fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        search: String,
        mut query: ProductQuery,
    ) -> Result<ProductPage, CatalogError> {
        query.search = Some(search);
        normalize_query(&mut query)?;
        self.repository
            .list_products(&query)
            .await
            .map_err(CatalogError::Repository)
    }
}

pub struct GetProductBySlug<R> {
    repository: R,
}

impl<R> GetProductBySlug<R>
where
    R: CatalogRepository,
{
    pub const fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, slug: String) -> Result<Option<ProductDetail>, CatalogError> {
        if !valid_slug(&slug) {
            return Ok(None);
        }
        self.repository
            .get_product_by_slug(&slug)
            .await
            .map_err(CatalogError::Repository)
    }
}

pub struct ListCategories<R> {
    repository: R,
}

impl<R> ListCategories<R>
where
    R: CatalogRepository,
{
    pub const fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self) -> Result<Vec<CategoryView>, CatalogError> {
        self.repository
            .list_categories()
            .await
            .map_err(CatalogError::Repository)
    }
}

fn normalize_query(query: &mut ProductQuery) -> Result<(), CatalogError> {
    if query.page == 0 {
        return Err(CatalogError::InvalidPage);
    }
    if query.per_page == 0 || query.per_page > 48 {
        return Err(CatalogError::InvalidPerPage);
    }
    if query.min_price.is_some_and(|price| price < 0)
        || query.max_price.is_some_and(|price| price < 0)
        || matches!((query.min_price, query.max_price), (Some(min), Some(max)) if min > max)
    {
        return Err(CatalogError::InvalidPriceRange);
    }
    if let Some(search) = query.search.as_mut() {
        *search = search.trim().to_owned();
        if search.chars().count() > 100 {
            return Err(CatalogError::SearchTooLong);
        }
        if search.is_empty() {
            query.search = None;
        }
    }
    if let Some(slug) = query.category_slug.as_ref()
        && !valid_slug(slug)
    {
        return Err(CatalogError::InvalidCategorySlug);
    }
    Ok(())
}

fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 160
        && slug.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        })
}

#[cfg(test)]
mod tests {
    use super::{CatalogError, ProductQuery, normalize_query};

    #[test]
    fn pagination_and_price_bounds_are_validated() {
        let mut query = ProductQuery {
            page: 0,
            per_page: 24,
            ..ProductQuery::default()
        };
        assert!(matches!(
            normalize_query(&mut query),
            Err(CatalogError::InvalidPage)
        ));
        let mut query = ProductQuery {
            page: 1,
            per_page: 49,
            ..ProductQuery::default()
        };
        assert!(matches!(
            normalize_query(&mut query),
            Err(CatalogError::InvalidPerPage)
        ));
        let mut query = ProductQuery {
            page: 1,
            per_page: 24,
            min_price: Some(20),
            max_price: Some(10),
            ..ProductQuery::default()
        };
        assert!(matches!(
            normalize_query(&mut query),
            Err(CatalogError::InvalidPriceRange)
        ));
    }
}
