use application::{
    AdminAuthRecord, AdminCatalogRepository, AdminOrderRepository, AuthRepository,
    CartQuoteRepository, CartVariant, CatalogRepository, CategoryView, CheckoutRepository,
    CmsRepository, OrderAccessRepository, OrderTransitionResult, PrivateOrderReceipt,
    ProductDetail, ProductImageView, ProductPage, ProductQuery, ProductSort, ProductSummary,
    ProductVariantView, SessionRecord,
};
use domain::{
    AdminOrderStatus, AdminPrincipal, AdminRole, BannerInput, Category, CategoryId, CategoryInput,
    CheckoutRequest, CheckoutResult, ContentPageInput, FeaturedProductInput, InventoryAdjustment,
    Money, Product, ProductId, ProductInput, ProductVariantId, StoreSettingsInput, TrackingUpdate,
    VariantInput,
};
use sha2::{Digest, Sha256};
use shared::CatalogProduct;
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

#[derive(Clone)]
pub struct AuthRepositoryAdapter {
    pool: PgPool,
}
impl AuthRepositoryAdapter {
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct AdminAuthRow {
    id: Uuid,
    password_hash: String,
    role: String,
}
#[derive(sqlx::FromRow)]
struct SessionRow {
    admin_user_id: Uuid,
    role: String,
    csrf_token_hash: String,
    expires_at: OffsetDateTime,
}

fn parse_role(role: &str) -> Result<AdminRole, String> {
    match role {
        "super_admin" => Ok(AdminRole::SuperAdmin),
        "admin" => Ok(AdminRole::Admin),
        _ => Err("peran admin tidak valid".to_owned()),
    }
}

#[async_trait::async_trait]
impl AuthRepository for AuthRepositoryAdapter {
    async fn find_admin_by_email(&self, email: &str) -> Result<Option<AdminAuthRecord>, String> {
        let row = sqlx::query_as::<_, AdminAuthRow>("SELECT id, password_hash, role FROM admin_users WHERE lower(email) = lower($1) LIMIT 1")
            .bind(email).fetch_optional(&self.pool).await.map_err(|e| e.to_string())?;
        row.map(|r| {
            Ok(AdminAuthRecord {
                id: r.id,
                password_hash: r.password_hash,
                role: parse_role(&r.role)?,
            })
        })
        .transpose()
    }
    async fn create_session(
        &self,
        admin_id: Uuid,
        token_hash: &str,
        csrf_token_hash: &str,
        expires_at: OffsetDateTime,
    ) -> Result<(), String> {
        sqlx::query("INSERT INTO sessions (admin_user_id, expires_at, token_hash, csrf_token_hash) VALUES ($1, $2, $3, $4)")
            .bind(admin_id).bind(expires_at).bind(token_hash).bind(csrf_token_hash).execute(&self.pool).await.map_err(|e| e.to_string()).map(|_| ())
    }
    async fn find_session(&self, token_hash: &str) -> Result<Option<SessionRecord>, String> {
        let row = sqlx::query_as::<_, SessionRow>("SELECT s.admin_user_id, a.role, s.csrf_token_hash, s.expires_at FROM sessions s JOIN admin_users a ON a.id=s.admin_user_id WHERE s.token_hash=$1 AND s.expires_at > now() LIMIT 1")
            .bind(token_hash).fetch_optional(&self.pool).await.map_err(|e| e.to_string())?;
        row.map(|r| {
            Ok(SessionRecord {
                principal: AdminPrincipal {
                    id: r.admin_user_id,
                    role: parse_role(&r.role)?,
                },
                csrf_token_hash: r.csrf_token_hash,
                expires_at: r.expires_at,
            })
        })
        .transpose()
    }
    async fn invalidate_session(&self, token_hash: &str) -> Result<(), String> {
        sqlx::query("DELETE FROM sessions WHERE token_hash=$1")
            .bind(token_hash)
            .execute(&self.pool)
            .await
            .map_err(|e| e.to_string())
            .map(|_| ())
    }
    async fn audit(
        &self,
        admin_id: Option<Uuid>,
        event: &str,
        ip: Option<&str>,
        user_agent: Option<&str>,
    ) -> Result<(), String> {
        sqlx::query("INSERT INTO security_audit_logs (admin_user_id,event,ip_address,user_agent) VALUES ($1,$2,$3,$4)").bind(admin_id).bind(event).bind(ip).bind(user_agent).execute(&self.pool).await.map_err(|e| e.to_string()).map(|_| ())
    }
}

#[derive(Clone)]
pub struct AdminCatalogRepositoryAdapter {
    pool: PgPool,
}
impl AdminCatalogRepositoryAdapter {
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl AdminCatalogRepository for AdminCatalogRepositoryAdapter {
    async fn create_product(&self, input: &ProductInput) -> Result<Uuid, String> {
        let id = Uuid::new_v4();
        sqlx::query("INSERT INTO products (id,category_id,name,slug,sku,description,base_price) VALUES ($1,$2,$3,$4,$5,$6,$7)")
            .bind(id).bind(input.category_id).bind(input.name.trim()).bind(input.slug.trim()).bind(input.sku.trim()).bind(&input.description).bind(input.base_price).execute(&self.pool).await.map_err(|e| e.to_string()).map(|_| id)
    }
    async fn update_product(&self, id: Uuid, input: &ProductInput) -> Result<bool, String> {
        sqlx::query("UPDATE products SET category_id=$2,name=$3,slug=$4,sku=$5,description=$6,base_price=$7,updated_at=now() WHERE id=$1")
            .bind(id).bind(input.category_id).bind(input.name.trim()).bind(input.slug.trim()).bind(input.sku.trim()).bind(&input.description).bind(input.base_price).execute(&self.pool).await.map_err(|e| e.to_string()).map(|r| r.rows_affected() == 1)
    }
    async fn set_product_active(&self, id: Uuid, active: bool) -> Result<bool, String> {
        sqlx::query("UPDATE products SET is_active=$2,updated_at=now() WHERE id=$1")
            .bind(id)
            .bind(active)
            .execute(&self.pool)
            .await
            .map_err(|e| e.to_string())
            .map(|r| r.rows_affected() == 1)
    }
    async fn create_variant(&self, input: &VariantInput) -> Result<Uuid, String> {
        let id = Uuid::new_v4();
        sqlx::query("INSERT INTO product_variants (id,product_id,name,sku,attributes,price_override,stock_quantity) VALUES ($1,$2,$3,$4,$5,$6,$7)")
            .bind(id).bind(input.product_id).bind(input.name.trim()).bind(input.sku.trim()).bind(&input.attributes).bind(input.price_override).bind(input.stock_quantity).execute(&self.pool).await.map_err(|e| e.to_string()).map(|_| id)
    }
    async fn adjust_inventory(
        &self,
        admin_id: Uuid,
        input: &InventoryAdjustment,
    ) -> Result<i32, String> {
        let mut tx = self.pool.begin().await.map_err(|e| e.to_string())?;
        let current: Option<i32> = sqlx::query_scalar(
            "SELECT stock_quantity FROM product_variants WHERE id=$1 AND is_active=true FOR UPDATE",
        )
        .bind(input.variant_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
        let Some(current) = current else {
            return Err("variant_not_found".to_owned());
        };
        let new_stock = current
            .checked_add(input.quantity_change)
            .ok_or_else(|| "stock_overflow".to_owned())?;
        if new_stock < 0 {
            return Err("insufficient_stock".to_owned());
        }
        sqlx::query("UPDATE product_variants SET stock_quantity=$2 WHERE id=$1")
            .bind(input.variant_id)
            .bind(new_stock)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
        sqlx::query("INSERT INTO inventory_movements (variant_id,admin_user_id,quantity_change,reason) VALUES ($1,$2,$3,'adjustment')").bind(input.variant_id).bind(admin_id).bind(input.quantity_change).execute(&mut *tx).await.map_err(|e| e.to_string())?;
        tx.commit().await.map_err(|e| e.to_string())?;
        Ok(new_stock)
    }
    async fn create_category(&self, input: &CategoryInput) -> Result<Uuid, String> {
        let id = Uuid::new_v4();
        sqlx::query("INSERT INTO categories (id,name,slug,description) VALUES ($1,$2,$3,$4)")
            .bind(id)
            .bind(input.name.trim())
            .bind(input.slug.trim())
            .bind(&input.description)
            .execute(&self.pool)
            .await
            .map_err(|e| e.to_string())
            .map(|_| id)
    }
    async fn set_category_active(&self, id: Uuid, active: bool) -> Result<bool, String> {
        sqlx::query("UPDATE categories SET is_active=$2,updated_at=now() WHERE id=$1")
            .bind(id)
            .bind(active)
            .execute(&self.pool)
            .await
            .map_err(|e| e.to_string())
            .map(|r| r.rows_affected() == 1)
    }
}

#[async_trait::async_trait]
impl AdminOrderRepository for AdminCatalogRepositoryAdapter {
    async fn transition_order(
        &self,
        admin_id: Uuid,
        order_id: Uuid,
        target: AdminOrderStatus,
        note: Option<&str>,
    ) -> Result<OrderTransitionResult, String> {
        let mut tx = self.pool.begin().await.map_err(|e| e.to_string())?;
        let Some((current_raw, payment_status)): Option<(String, String)> =
            sqlx::query_as("SELECT status,payment_status FROM orders WHERE id=$1 FOR UPDATE")
                .bind(order_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(|e| e.to_string())?
        else {
            return Err("order_not_found".to_owned());
        };
        let current = AdminOrderStatus::parse(&current_raw)
            .ok_or_else(|| "invalid_order_status".to_owned())?;
        if current == target {
            tx.commit().await.map_err(|e| e.to_string())?;
            return Ok(OrderTransitionResult::AlreadyApplied);
        }
        if !current.can_transition_to(target) {
            return Err("invalid_transition".to_owned());
        }
        if target == AdminOrderStatus::Cancelled {
            let released: i64 = sqlx::query_scalar("SELECT count(*) FROM inventory_movements WHERE reference_id=$1 AND reason='release'").bind(order_id).fetch_one(&mut *tx).await.map_err(|e| e.to_string())?;
            if released == 0 {
                let items = sqlx::query_as::<_, ReleaseItemRow>("SELECT variant_id,quantity FROM order_items WHERE order_id=$1 AND variant_id IS NOT NULL ORDER BY variant_id FOR UPDATE").bind(order_id).fetch_all(&mut *tx).await.map_err(|e| e.to_string())?;
                for item in items {
                    if let Some(variant_id) = item.variant_id {
                        sqlx::query("UPDATE product_variants SET stock_quantity=stock_quantity+$2 WHERE id=$1").bind(variant_id).bind(item.quantity).execute(&mut *tx).await.map_err(|e| e.to_string())?;
                        sqlx::query("INSERT INTO inventory_movements (variant_id,quantity_change,reason,reference_id,admin_user_id) VALUES ($1,$2,'release',$3,$4)").bind(variant_id).bind(item.quantity).bind(order_id).bind(admin_id).execute(&mut *tx).await.map_err(|e| e.to_string())?;
                    }
                }
            }
        }
        let (new_payment, deadline): (&str, Option<OffsetDateTime>) =
            if target == AdminOrderStatus::Paid {
                ("paid", None)
            } else {
                (
                    if payment_status == "paid" {
                        "paid"
                    } else {
                        &payment_status
                    },
                    None,
                )
            };
        sqlx::query("UPDATE orders SET status=$2,payment_status=$3,payment_deadline=$4,admin_notes=COALESCE($5,admin_notes),updated_at=now() WHERE id=$1").bind(order_id).bind(target.as_str()).bind(new_payment).bind(deadline).bind(note).execute(&mut *tx).await.map_err(|e| e.to_string())?;
        sqlx::query("INSERT INTO order_status_history (order_id,actor_admin_id,previous_status,new_status,notes) VALUES ($1,$2,$3,$4,$5)").bind(order_id).bind(admin_id).bind(current_raw).bind(target.as_str()).bind(note).execute(&mut *tx).await.map_err(|e| e.to_string())?;
        let event = match target {
            AdminOrderStatus::Paid => "order_payment_confirmed",
            AdminOrderStatus::Processing => "order_processing_started",
            AdminOrderStatus::Shipped => "order_shipped",
            AdminOrderStatus::Completed => "order_completed",
            AdminOrderStatus::Cancelled => "order_cancelled",
            AdminOrderStatus::PendingPayment => "order_processing_started",
        };
        sqlx::query(
            "INSERT INTO security_audit_logs (admin_user_id,event,metadata) VALUES ($1,$2,$3)",
        )
        .bind(admin_id)
        .bind(event)
        .bind(serde_json::json!({"order_id": order_id}))
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
        tx.commit().await.map_err(|e| e.to_string())?;
        Ok(OrderTransitionResult::Applied)
    }
    async fn update_tracking(
        &self,
        admin_id: Uuid,
        order_id: Uuid,
        tracking: &TrackingUpdate,
    ) -> Result<bool, String> {
        let mut tx = self.pool.begin().await.map_err(|e| e.to_string())?;
        let result = sqlx::query("UPDATE orders SET courier_name=$2,tracking_number=$3,updated_at=now() WHERE id=$1 AND status IN ('processing','shipped')").bind(order_id).bind(tracking.courier_name.trim()).bind(tracking.tracking_number.trim()).execute(&mut *tx).await.map_err(|e| e.to_string())?;
        if result.rows_affected() == 1 {
            sqlx::query("INSERT INTO security_audit_logs (admin_user_id,event,metadata) VALUES ($1,'order_tracking_updated',$2)").bind(admin_id).bind(serde_json::json!({"order_id": order_id})).execute(&mut *tx).await.map_err(|e| e.to_string())?;
            tx.commit().await.map_err(|e| e.to_string())?;
            Ok(true)
        } else {
            tx.rollback().await.map_err(|e| e.to_string())?;
            Ok(false)
        }
    }
}

#[async_trait::async_trait]
impl CmsRepository for AdminCatalogRepositoryAdapter {
    async fn get_settings(&self) -> Result<serde_json::Value, String> {
        sqlx::query_scalar(
            "SELECT COALESCE(jsonb_object_agg(key,value),'{}'::jsonb) FROM store_settings",
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| e.to_string())
    }
    async fn update_settings(
        &self,
        admin_id: Uuid,
        input: &StoreSettingsInput,
    ) -> Result<(), String> {
        let values = [
            ("store_name", serde_json::json!(input.store_name.trim())),
            ("contact_email", serde_json::json!(input.email.trim())),
            ("contact_phone", serde_json::json!(input.phone.trim())),
            (
                "whatsapp_number",
                serde_json::json!(
                    domain::normalize_whatsapp(&input.whatsapp).ok_or("invalid_whatsapp")?
                ),
            ),
            ("bank_name", serde_json::json!(input.bank_name.trim())),
            (
                "bank_account_number",
                serde_json::json!(input.bank_account_number.trim()),
            ),
            (
                "bank_account_name",
                serde_json::json!(input.bank_account_name.trim()),
            ),
            (
                "shipping_fee_idr",
                serde_json::json!(input.shipping_fee_idr),
            ),
            (
                "logo_url",
                serde_json::json!(input.logo_url.as_deref().unwrap_or("")),
            ),
        ];
        let mut tx = self.pool.begin().await.map_err(|e| e.to_string())?;
        for (key, value) in values {
            sqlx::query("INSERT INTO store_settings(key,value,updated_at) VALUES($1,$2,now()) ON CONFLICT(key) DO UPDATE SET value=EXCLUDED.value,updated_at=now()").bind(key).bind(value).execute(&mut *tx).await.map_err(|e| e.to_string())?;
        }
        sqlx::query("INSERT INTO security_audit_logs(admin_user_id,event,metadata) VALUES($1,'settings_updated',$2)").bind(admin_id).bind(serde_json::json!({"scope":"store"})).execute(&mut *tx).await.map_err(|e| e.to_string())?;
        tx.commit().await.map_err(|e| e.to_string())
    }
    async fn manage_banner(&self, admin_id: Uuid, input: &BannerInput) -> Result<Uuid, String> {
        let id: Uuid=sqlx::query_scalar("INSERT INTO banners(id,title,subtitle,image_url,link_url,sort_order,is_active) VALUES($1,$2,$3,$4,$5,$6,$7) ON CONFLICT(title) DO UPDATE SET subtitle=EXCLUDED.subtitle,image_url=EXCLUDED.image_url,link_url=EXCLUDED.link_url,sort_order=EXCLUDED.sort_order,is_active=EXCLUDED.is_active,updated_at=now() RETURNING id").bind(Uuid::new_v4()).bind(input.title.trim()).bind(&input.subtitle).bind(input.image_url.trim()).bind(&input.link_url).bind(input.sort_order).bind(input.is_active).fetch_one(&self.pool).await.map_err(|e| e.to_string())?;
        let _=sqlx::query("INSERT INTO security_audit_logs(admin_user_id,event,metadata) VALUES($1,'banner_updated',$2)").bind(admin_id).bind(serde_json::json!({"banner_id":id})).execute(&self.pool).await;
        Ok(id)
    }
    async fn manage_content_page(
        &self,
        admin_id: Uuid,
        input: &ContentPageInput,
    ) -> Result<Uuid, String> {
        let id: Uuid=sqlx::query_scalar("INSERT INTO content_pages(id,slug,title,body,is_published) VALUES($1,$2,$3,$4,$5) ON CONFLICT(slug) DO UPDATE SET title=EXCLUDED.title,body=EXCLUDED.body,is_published=EXCLUDED.is_published,updated_at=now() RETURNING id").bind(Uuid::new_v4()).bind(input.slug.trim()).bind(input.title.trim()).bind(&input.body).bind(input.is_published).fetch_one(&self.pool).await.map_err(|e| e.to_string())?;
        let _=sqlx::query("INSERT INTO security_audit_logs(admin_user_id,event,metadata) VALUES($1,'content_updated',$2)").bind(admin_id).bind(serde_json::json!({"slug":input.slug})).execute(&self.pool).await;
        Ok(id)
    }
    async fn set_featured_product(
        &self,
        admin_id: Uuid,
        input: &FeaturedProductInput,
    ) -> Result<(), String> {
        sqlx::query("INSERT INTO featured_products(product_id,sort_order) VALUES($1,$2) ON CONFLICT(product_id) DO UPDATE SET sort_order=EXCLUDED.sort_order").bind(input.product_id).bind(input.sort_order).execute(&self.pool).await.map_err(|e|e.to_string())?;
        sqlx::query("INSERT INTO security_audit_logs(admin_user_id,event,metadata) VALUES($1,'featured_products_updated',$2)").bind(admin_id).bind(serde_json::json!({"product_id":input.product_id})).execute(&self.pool).await.map_err(|e|e.to_string()).map(|_| ())
    }
    async fn get_featured_products(&self) -> Result<Vec<Uuid>, String> {
        sqlx::query_scalar(
            "SELECT product_id FROM featured_products ORDER BY sort_order,product_id",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| e.to_string())
    }
    async fn get_content_page(&self, slug: &str) -> Result<Option<(String, String)>, String> {
        sqlx::query_as("SELECT title,body FROM content_pages WHERE slug=$1 AND is_published=true")
            .bind(slug)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| e.to_string())
    }
}

#[derive(Clone)]
pub struct CategoryRepository {
    pool: PgPool,
}

impl CategoryRepository {
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_by_id(&self, id: CategoryId) -> Result<Option<Category>, RepositoryError> {
        let row = sqlx::query_as::<_, CategoryRow>(
            "SELECT id, name, slug, description, is_active, created_at, updated_at FROM categories WHERE id = $1",
        )
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(CategoryRow::into_domain))
    }

    pub async fn create(&self, category: &Category) -> Result<Category, RepositoryError> {
        let row = sqlx::query_as::<_, CategoryRow>(
            "INSERT INTO categories (id, name, slug, description, is_active, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id, name, slug, description, is_active, created_at, updated_at",
        )
        .bind(category.id.0)
        .bind(&category.name)
        .bind(&category.slug)
        .bind(&category.description)
        .bind(category.is_active)
        .bind(category.created_at)
        .bind(category.updated_at)
        .fetch_one(&self.pool)
        .await?;
        Ok(row.into_domain())
    }

    pub async fn set_active(
        &self,
        id: CategoryId,
        is_active: bool,
    ) -> Result<bool, RepositoryError> {
        let result =
            sqlx::query("UPDATE categories SET is_active = $2, updated_at = now() WHERE id = $1")
                .bind(id.0)
                .bind(is_active)
                .execute(&self.pool)
                .await?;
        Ok(result.rows_affected() == 1)
    }
}

#[derive(Clone)]
pub struct ProductRepository {
    pool: PgPool,
}

impl ProductRepository {
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_by_id(&self, id: ProductId) -> Result<Option<Product>, RepositoryError> {
        let row = sqlx::query_as::<_, ProductRow>(
            "SELECT id, category_id, name, slug, sku, description, base_price, is_active, created_at, updated_at FROM products WHERE id = $1",
        )
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(ProductRow::into_domain))
    }

    pub async fn create(&self, product: &Product) -> Result<Product, RepositoryError> {
        let row = sqlx::query_as::<_, ProductRow>(
            "INSERT INTO products (id, category_id, name, slug, sku, description, base_price, is_active, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) RETURNING id, category_id, name, slug, sku, description, base_price, is_active, created_at, updated_at",
        )
        .bind(product.id.0)
        .bind(product.category_id.map(|value| value.0))
        .bind(&product.name)
        .bind(&product.slug)
        .bind(&product.sku)
        .bind(&product.description)
        .bind(product.base_price)
        .bind(product.is_active)
        .bind(product.created_at)
        .bind(product.updated_at)
        .fetch_one(&self.pool)
        .await?;
        Ok(row.into_domain())
    }

    pub async fn set_active(
        &self,
        id: ProductId,
        is_active: bool,
    ) -> Result<bool, RepositoryError> {
        let result =
            sqlx::query("UPDATE products SET is_active = $2, updated_at = now() WHERE id = $1")
                .bind(id.0)
                .bind(is_active)
                .execute(&self.pool)
                .await?;
        Ok(result.rows_affected() == 1)
    }

    pub async fn list_active_catalog(&self) -> Result<Vec<CatalogProduct>, RepositoryError> {
        let rows = sqlx::query_as::<_, CatalogProductRow>(
            "SELECT p.id, p.name, p.slug, c.name AS category_name, p.description, p.base_price AS price_idr, image.image_url
             FROM products p
             LEFT JOIN categories c ON c.id = p.category_id AND c.is_active
             LEFT JOIN LATERAL (
                 SELECT pi.image_url FROM product_images pi
                 WHERE pi.product_id = p.id ORDER BY pi.sort_order, pi.id LIMIT 1
             ) image ON TRUE
             WHERE p.is_active ORDER BY p.created_at DESC, p.name",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(CatalogProductRow::into_dto).collect())
    }

    pub async fn list_products_page(
        &self,
        query: &ProductQuery,
    ) -> Result<ProductPage, RepositoryError> {
        let mut data = QueryBuilder::<Postgres>::new(
            "SELECT p.id, p.name, p.slug, p.sku, c.name AS category_name, p.description, p.base_price AS price_idr,
             image.image_url, EXISTS (SELECT 1 FROM product_variants av WHERE av.product_id = p.id AND av.is_active AND av.stock_quantity > 0) AS is_available
             FROM products p
             LEFT JOIN categories c ON c.id = p.category_id AND c.is_active
             LEFT JOIN LATERAL (SELECT pi.image_url FROM product_images pi WHERE pi.product_id = p.id ORDER BY pi.sort_order, pi.id LIMIT 1) image ON TRUE
             WHERE p.is_active",
        );
        append_product_filters(&mut data, query);
        append_product_order(&mut data, query.sort);
        let offset = i64::from(query.page.saturating_sub(1)) * i64::from(query.per_page);
        data.push(" LIMIT ").push_bind(i64::from(query.per_page));
        data.push(" OFFSET ").push_bind(offset);
        let items = data
            .build_query_as::<ProductSummaryRow>()
            .fetch_all(&self.pool)
            .await?;

        let mut count = QueryBuilder::<Postgres>::new(
            "SELECT count(*)::bigint FROM products p
             LEFT JOIN categories c ON c.id = p.category_id AND c.is_active
             WHERE p.is_active",
        );
        append_product_filters(&mut count, query);
        let total_items = count
            .build_query_scalar::<i64>()
            .fetch_one(&self.pool)
            .await?;
        let total_pages = if total_items == 0 {
            0
        } else {
            ((total_items as u64 + u64::from(query.per_page) - 1) / u64::from(query.per_page))
                as u32
        };
        Ok(ProductPage {
            items: items
                .into_iter()
                .map(ProductSummaryRow::into_domain)
                .collect(),
            page: query.page,
            per_page: query.per_page,
            total_items: total_items as u64,
            total_pages,
        })
    }

    pub async fn get_product_detail(
        &self,
        slug: &str,
    ) -> Result<Option<ProductDetail>, RepositoryError> {
        let row = sqlx::query_as::<_, ProductSummaryRow>(
            "SELECT p.id, p.name, p.slug, p.sku, c.name AS category_name, p.description, p.base_price AS price_idr,
             image.image_url, EXISTS (SELECT 1 FROM product_variants av WHERE av.product_id = p.id AND av.is_active AND av.stock_quantity > 0) AS is_available
             FROM products p
             LEFT JOIN categories c ON c.id = p.category_id AND c.is_active
             LEFT JOIN LATERAL (SELECT pi.image_url FROM product_images pi WHERE pi.product_id = p.id ORDER BY pi.sort_order, pi.id LIMIT 1) image ON TRUE
             WHERE p.slug = $1 AND p.is_active",
        )
        .bind(slug)
        .fetch_optional(&self.pool)
        .await?;
        let Some(summary) = row.map(ProductSummaryRow::into_domain) else {
            return Ok(None);
        };
        let images = sqlx::query_as::<_, ProductImageRow>("SELECT image_url, alt_text, sort_order FROM product_images WHERE product_id = $1 ORDER BY sort_order, id")
            .bind(summary.id.parse::<Uuid>().map_err(|_| sqlx::Error::Protocol("invalid product id".to_owned()))?)
            .fetch_all(&self.pool)
            .await?
            .into_iter()
            .map(ProductImageRow::into_domain)
            .collect();
        let variants = sqlx::query_as::<_, ProductVariantRow>(
            "SELECT pv.id, pv.sku, pv.name, pv.attributes, COALESCE(pv.price_override, p.base_price) AS price_idr, pv.stock_quantity
             FROM product_variants pv JOIN products p ON p.id = pv.product_id
             WHERE pv.product_id = $1 AND pv.is_active ORDER BY pv.name, pv.id",
        )
        .bind(summary.id.parse::<Uuid>().map_err(|_| sqlx::Error::Protocol("invalid product id".to_owned()))?)
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(ProductVariantRow::into_domain)
        .collect();
        Ok(Some(ProductDetail {
            summary,
            images,
            variants,
        }))
    }

    pub async fn list_active_categories(&self) -> Result<Vec<CategoryView>, RepositoryError> {
        Ok(sqlx::query_as::<_, CategoryViewRow>(
            "SELECT id, name, slug, description FROM categories WHERE is_active ORDER BY name",
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(CategoryViewRow::into_domain)
        .collect())
    }
}

fn append_product_filters(builder: &mut QueryBuilder<'_, Postgres>, query: &ProductQuery) {
    if let Some(search) = query.search.as_ref() {
        let pattern = format!("%{search}%");
        builder
            .push(" AND (p.name ILIKE ")
            .push_bind(pattern.clone())
            .push(" OR p.sku ILIKE ")
            .push_bind(pattern)
            .push(")");
    }
    if let Some(category_slug) = query.category_slug.as_ref() {
        builder
            .push(" AND c.slug = ")
            .push_bind(category_slug.clone());
    }
    if let Some(min_price) = query.min_price {
        builder.push(" AND p.base_price >= ").push_bind(min_price);
    }
    if let Some(max_price) = query.max_price {
        builder.push(" AND p.base_price <= ").push_bind(max_price);
    }
    if query.available_only {
        builder.push(" AND EXISTS (SELECT 1 FROM product_variants fv WHERE fv.product_id = p.id AND fv.is_active AND fv.stock_quantity > 0)");
    }
}

fn append_product_order(builder: &mut QueryBuilder<'_, Postgres>, sort: ProductSort) {
    match sort {
        ProductSort::PriceAsc => builder.push(" ORDER BY p.base_price ASC, p.id ASC"),
        ProductSort::PriceDesc => builder.push(" ORDER BY p.base_price DESC, p.id ASC"),
        ProductSort::Newest => builder.push(" ORDER BY p.created_at DESC, p.id DESC"),
    };
}

#[async_trait::async_trait]
impl CatalogRepository for ProductRepository {
    async fn list_products(&self, query: &ProductQuery) -> Result<ProductPage, String> {
        self.list_products_page(query)
            .await
            .map_err(|error| error.to_string())
    }

    async fn get_product_by_slug(&self, slug: &str) -> Result<Option<ProductDetail>, String> {
        self.get_product_detail(slug)
            .await
            .map_err(|error| error.to_string())
    }

    async fn list_categories(&self) -> Result<Vec<CategoryView>, String> {
        self.list_active_categories()
            .await
            .map_err(|error| error.to_string())
    }
}

#[async_trait::async_trait]
impl CartQuoteRepository for ProductRepository {
    async fn get_cart_variants(
        &self,
        ids: &[ProductVariantId],
    ) -> Result<Vec<CartVariant>, String> {
        let ids = ids.iter().map(|id| id.0).collect::<Vec<_>>();
        sqlx::query_as::<_, CartVariantRow>(
            "SELECT pv.id, p.name AS product_name, pv.name AS variant_name, pv.sku,
                    COALESCE(pv.price_override, p.base_price) AS price_idr,
                    pv.stock_quantity, (pv.is_active AND p.is_active) AS is_active
             FROM product_variants pv
             JOIN products p ON p.id = pv.product_id
             WHERE pv.id = ANY($1)",
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await
        .map(|rows| {
            rows.into_iter()
                .map(CartVariantRow::into_application)
                .collect()
        })
        .map_err(|error| error.to_string())
    }
}

#[async_trait::async_trait]
impl CheckoutRepository for ProductRepository {
    async fn create_order_atomic(
        &self,
        request: &CheckoutRequest,
    ) -> Result<CheckoutResult, String> {
        request.validate().map_err(|error| error.to_string())?;
        let mut tx = self.pool.begin().await.map_err(|error| error.to_string())?;
        if sqlx::query_scalar::<_, i64>("SELECT 1 FROM orders WHERE idempotency_key = $1")
            .bind(&request.idempotency_key)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|error| error.to_string())?
            .is_some()
        {
            return Err("duplicate idempotency key".to_owned());
        }

        let mut requested = Vec::<(ProductVariantId, i32)>::new();
        for item in &request.cart.items {
            if !(1..=domain::MAX_CART_QUANTITY).contains(&item.quantity) {
                return Err("jumlah produk tidak valid".to_owned());
            }
            if let Some(existing) = requested.iter_mut().find(|(id, _)| *id == item.variant_id) {
                existing.1 = existing
                    .1
                    .checked_add(item.quantity)
                    .ok_or_else(|| "jumlah produk terlalu besar".to_owned())?;
            } else {
                requested.push((item.variant_id, item.quantity));
            }
        }
        requested.sort_by_key(|(id, _)| id.0);
        let ids = requested.iter().map(|(id, _)| id.0).collect::<Vec<_>>();
        let variants = sqlx::query_as::<_, CheckoutVariantRow>(
            "SELECT pv.id, p.name AS product_name, pv.name AS variant_name, pv.sku,
                    COALESCE(pv.price_override, p.base_price) AS unit_price,
                    pv.stock_quantity, pv.is_active AND p.is_active AS is_active
             FROM product_variants pv JOIN products p ON p.id = pv.product_id
             WHERE pv.id = ANY($1) ORDER BY pv.id FOR UPDATE",
        )
        .bind(&ids)
        .fetch_all(&mut *tx)
        .await
        .map_err(|error| error.to_string())?;
        if variants.len() != requested.len() {
            return Err("produk tidak tersedia".to_owned());
        }

        let mut subtotal = 0_i64;
        let mut lines = Vec::with_capacity(requested.len());
        for (variant_id, quantity) in requested {
            let variant = variants
                .iter()
                .find(|variant| variant.id == variant_id.0)
                .ok_or_else(|| "produk tidak tersedia".to_owned())?;
            if !variant.is_active || variant.stock_quantity < quantity {
                return Err("stok produk tidak mencukupi".to_owned());
            }
            let line_total = variant
                .unit_price
                .checked_mul(i64::from(quantity))
                .ok_or_else(|| "total harga terlalu besar".to_owned())?;
            subtotal = subtotal
                .checked_add(line_total)
                .ok_or_else(|| "subtotal terlalu besar".to_owned())?;
            lines.push((variant, quantity, line_total));
        }

        let shipping_fee = sqlx::query_scalar::<_, Option<String>>(
            "SELECT value #>> '{}' FROM store_settings WHERE key = 'shipping_fee_idr'",
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| error.to_string())?
        .flatten()
        .and_then(|value| value.parse::<i64>().ok())
        .ok_or_else(|| "biaya pengiriman belum dikonfigurasi".to_owned())?;
        if shipping_fee < 0 {
            return Err("biaya pengiriman tidak valid".to_owned());
        }
        let total = subtotal
            .checked_add(shipping_fee)
            .ok_or_else(|| "total harga terlalu besar".to_owned())?;
        let order_id = Uuid::new_v4();
        let order_number = format!("ORD-{}", Uuid::new_v4().simple());
        let access_token = Uuid::new_v4().to_string();
        let access_token_hash = format!("{:x}", Sha256::digest(access_token.as_bytes()));
        let now = OffsetDateTime::now_utc();
        let deadline = now + time::Duration::hours(24);
        let shipping_address =
            serde_json::to_value(&request.shipping_address).map_err(|error| error.to_string())?;
        sqlx::query("INSERT INTO orders (id, order_number, access_token_hash, idempotency_key, guest_name, guest_email, guest_phone, shipping_address, order_notes, subtotal, shipping_fee, discount_amount, total, status, payment_status, payment_method, payment_deadline, created_at, updated_at) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,0,$12,'pending_payment','pending','bank_transfer',$13,$14,$14)")
            .bind(order_id).bind(&order_number).bind(&access_token_hash).bind(&request.idempotency_key)
            .bind(request.full_name.trim()).bind(request.email.trim()).bind(request.phone.trim())
            .bind(shipping_address).bind(request.order_notes.as_deref()).bind(subtotal).bind(total).bind(deadline).bind(now)
            .execute(&mut *tx).await.map_err(|error| error.to_string())?;
        sqlx::query("INSERT INTO order_status_history (order_id, previous_status, new_status, notes) VALUES ($1, NULL, 'pending_payment', 'Order dibuat dan menunggu pembayaran transfer bank')")
            .bind(order_id).execute(&mut *tx).await.map_err(|error| error.to_string())?;
        for (variant, quantity, line_total) in lines {
            sqlx::query("UPDATE product_variants SET stock_quantity = stock_quantity - $2 WHERE id = $1 AND stock_quantity >= $2")
                .bind(variant.id).bind(quantity).execute(&mut *tx).await.map_err(|error| error.to_string())?;
            sqlx::query("INSERT INTO inventory_movements (variant_id, quantity_change, reason, reference_id) VALUES ($1, $2, 'reservation', $3)")
                .bind(variant.id).bind(-quantity).bind(order_id).execute(&mut *tx).await.map_err(|error| error.to_string())?;
            sqlx::query("INSERT INTO order_items (order_id, variant_id, product_name_snapshot, variant_name_snapshot, sku_snapshot, unit_price, quantity, line_total) VALUES ($1,$2,$3,$4,$5,$6,$7,$8)")
                .bind(order_id).bind(variant.id).bind(&variant.product_name).bind(&variant.variant_name).bind(&variant.sku).bind(variant.unit_price).bind(quantity).bind(line_total)
                .execute(&mut *tx).await.map_err(|error| error.to_string())?;
        }
        tx.commit().await.map_err(|error| error.to_string())?;
        Ok(CheckoutResult {
            order_number,
            access_token,
            subtotal: Money(subtotal),
            shipping_fee: Money(shipping_fee),
            total: Money(total),
            payment_deadline: deadline.to_string(),
        })
    }

    async fn cancel_order_with_token(
        &self,
        order_number: &str,
        access_token_hash: &str,
    ) -> Result<bool, String> {
        let mut tx = self.pool.begin().await.map_err(|error| error.to_string())?;
        let Some((order_id, status)): Option<(Uuid, String)> = sqlx::query_as("SELECT id, status FROM orders WHERE order_number = $1 AND access_token_hash = $2 FOR UPDATE")
            .bind(order_number).bind(access_token_hash).fetch_optional(&mut *tx).await.map_err(|error| error.to_string())? else { return Ok(false); };
        if status == "cancelled" {
            return Ok(true);
        }
        if status != "pending_payment" {
            return Ok(false);
        }
        let items = sqlx::query_as::<_, ReleaseItemRow>("SELECT variant_id, quantity FROM order_items WHERE order_id = $1 AND variant_id IS NOT NULL ORDER BY variant_id FOR UPDATE")
            .bind(order_id).fetch_all(&mut *tx).await.map_err(|error| error.to_string())?;
        for item in items {
            if let Some(variant_id) = item.variant_id {
                sqlx::query("UPDATE product_variants SET stock_quantity = stock_quantity + $2 WHERE id = $1").bind(variant_id).bind(item.quantity).execute(&mut *tx).await.map_err(|error| error.to_string())?;
                sqlx::query("INSERT INTO inventory_movements (variant_id, quantity_change, reason, reference_id) VALUES ($1,$2,'release',$3)").bind(variant_id).bind(item.quantity).bind(order_id).execute(&mut *tx).await.map_err(|error| error.to_string())?;
            }
        }
        sqlx::query("UPDATE orders SET status = 'cancelled', updated_at = now() WHERE id = $1")
            .bind(order_id)
            .execute(&mut *tx)
            .await
            .map_err(|error| error.to_string())?;
        sqlx::query("INSERT INTO order_status_history (order_id, previous_status, new_status, notes) VALUES ($1,'pending_payment','cancelled','Order dibatalkan dan stok dilepas')").bind(order_id).execute(&mut *tx).await.map_err(|error| error.to_string())?;
        tx.commit().await.map_err(|error| error.to_string())?;
        Ok(true)
    }

    async fn release_expired_orders(&self) -> Result<u64, String> {
        let mut tx = self.pool.begin().await.map_err(|error| error.to_string())?;
        let orders = sqlx::query_scalar::<_, Uuid>("SELECT id FROM orders WHERE status = 'pending_payment' AND payment_deadline < now() ORDER BY id FOR UPDATE SKIP LOCKED")
            .fetch_all(&mut *tx).await.map_err(|error| error.to_string())?;
        for order_id in &orders {
            let items = sqlx::query_as::<_, ReleaseItemRow>("SELECT variant_id, quantity FROM order_items WHERE order_id = $1 AND variant_id IS NOT NULL ORDER BY variant_id FOR UPDATE")
                .bind(order_id).fetch_all(&mut *tx).await.map_err(|error| error.to_string())?;
            for item in items {
                if let Some(variant_id) = item.variant_id {
                    sqlx::query("UPDATE product_variants SET stock_quantity = stock_quantity + $2 WHERE id = $1").bind(variant_id).bind(item.quantity).execute(&mut *tx).await.map_err(|error| error.to_string())?;
                    sqlx::query("INSERT INTO inventory_movements (variant_id, quantity_change, reason, reference_id) VALUES ($1,$2,'release',$3)").bind(variant_id).bind(item.quantity).bind(order_id).execute(&mut *tx).await.map_err(|error| error.to_string())?;
                }
            }
            sqlx::query("UPDATE orders SET status = 'cancelled', updated_at = now() WHERE id = $1 AND status = 'pending_payment'").bind(order_id).execute(&mut *tx).await.map_err(|error| error.to_string())?;
            sqlx::query("INSERT INTO order_status_history (order_id, previous_status, new_status, notes) VALUES ($1,'pending_payment','cancelled','Pembayaran kedaluwarsa dan stok dilepas')").bind(order_id).execute(&mut *tx).await.map_err(|error| error.to_string())?;
        }
        tx.commit().await.map_err(|error| error.to_string())?;
        Ok(orders.len() as u64)
    }
}

#[async_trait::async_trait]
impl OrderAccessRepository for ProductRepository {
    async fn find_private_order(
        &self,
        order_number: &str,
        access_token_hash: &str,
    ) -> Result<Option<PrivateOrderReceipt>, String> {
        sqlx::query_as::<_, PrivateOrderRow>("SELECT order_number, status, payment_status, total, payment_deadline FROM orders WHERE order_number = $1 AND access_token_hash = $2")
            .bind(order_number).bind(access_token_hash).fetch_optional(&self.pool).await
            .map(|row| row.map(PrivateOrderRow::into_receipt)).map_err(|error| error.to_string())
    }
}

#[derive(FromRow)]
struct PrivateOrderRow {
    order_number: String,
    status: String,
    payment_status: String,
    total: i64,
    payment_deadline: Option<OffsetDateTime>,
}

impl PrivateOrderRow {
    fn into_receipt(self) -> PrivateOrderReceipt {
        PrivateOrderReceipt {
            order_number: self.order_number,
            status: self.status,
            payment_status: self.payment_status,
            total_idr: self.total,
            payment_deadline: self.payment_deadline.map(|value| value.to_string()),
        }
    }
}

#[derive(FromRow)]
struct CheckoutVariantRow {
    id: Uuid,
    product_name: String,
    variant_name: String,
    sku: String,
    unit_price: i64,
    stock_quantity: i32,
    is_active: bool,
}

#[derive(FromRow)]
struct ReleaseItemRow {
    variant_id: Option<Uuid>,
    quantity: i32,
}

#[derive(FromRow)]
struct CartVariantRow {
    id: Uuid,
    product_name: String,
    variant_name: String,
    sku: String,
    price_idr: i64,
    stock_quantity: i32,
    is_active: bool,
}

impl CartVariantRow {
    fn into_application(self) -> CartVariant {
        CartVariant {
            variant_id: ProductVariantId(self.id),
            product_name: self.product_name,
            variant_name: self.variant_name,
            sku: self.sku,
            price_idr: self.price_idr,
            stock_quantity: self.stock_quantity,
            is_active: self.is_active,
        }
    }
}

#[derive(FromRow)]
struct ProductSummaryRow {
    id: Uuid,
    name: String,
    slug: String,
    sku: String,
    category_name: Option<String>,
    description: Option<String>,
    price_idr: i64,
    image_url: Option<String>,
    is_available: bool,
}

impl ProductSummaryRow {
    fn into_domain(self) -> ProductSummary {
        ProductSummary {
            id: self.id.to_string(),
            name: self.name,
            slug: self.slug,
            sku: self.sku,
            category_name: self.category_name,
            description: self.description,
            price_idr: self.price_idr,
            image_url: self.image_url,
            is_available: self.is_available,
        }
    }
}

#[derive(FromRow)]
struct ProductImageRow {
    image_url: String,
    alt_text: String,
    sort_order: i32,
}

impl ProductImageRow {
    fn into_domain(self) -> ProductImageView {
        ProductImageView {
            image_url: self.image_url,
            alt_text: self.alt_text,
            sort_order: self.sort_order,
        }
    }
}

#[derive(FromRow)]
struct ProductVariantRow {
    id: Uuid,
    sku: String,
    name: String,
    attributes: serde_json::Value,
    price_idr: i64,
    stock_quantity: i32,
}

impl ProductVariantRow {
    fn into_domain(self) -> ProductVariantView {
        ProductVariantView {
            id: self.id.to_string(),
            sku: self.sku,
            name: self.name,
            attributes: self.attributes,
            price_idr: self.price_idr,
            stock_quantity: self.stock_quantity,
            is_available: self.stock_quantity > 0,
        }
    }
}

#[derive(FromRow)]
struct CategoryViewRow {
    id: Uuid,
    name: String,
    slug: String,
    description: Option<String>,
}

impl CategoryViewRow {
    fn into_domain(self) -> CategoryView {
        CategoryView {
            id: self.id.to_string(),
            name: self.name,
            slug: self.slug,
            description: self.description,
        }
    }
}

#[derive(FromRow)]
struct CategoryRow {
    id: Uuid,
    name: String,
    slug: String,
    description: Option<String>,
    is_active: bool,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl CategoryRow {
    fn into_domain(self) -> Category {
        Category {
            id: CategoryId(self.id),
            name: self.name,
            slug: self.slug,
            description: self.description,
            is_active: self.is_active,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

#[derive(FromRow)]
struct ProductRow {
    id: Uuid,
    category_id: Option<Uuid>,
    name: String,
    slug: String,
    sku: String,
    description: Option<String>,
    base_price: i64,
    is_active: bool,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl ProductRow {
    fn into_domain(self) -> Product {
        Product {
            id: ProductId(self.id),
            category_id: self.category_id.map(CategoryId),
            name: self.name,
            slug: self.slug,
            sku: self.sku,
            description: self.description,
            base_price: self.base_price,
            is_active: self.is_active,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

#[derive(FromRow)]
struct CatalogProductRow {
    id: Uuid,
    name: String,
    slug: String,
    category_name: Option<String>,
    description: Option<String>,
    price_idr: i64,
    image_url: Option<String>,
}

impl CatalogProductRow {
    fn into_dto(self) -> CatalogProduct {
        CatalogProduct {
            id: self.id.to_string(),
            name: self.name,
            slug: self.slug,
            category_name: self.category_name,
            description: self.description,
            price_idr: self.price_idr,
            image_url: self.image_url,
        }
    }
}
