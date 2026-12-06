use application::{
    CheckoutRepository, OrderAccessRepository, ProductQuery, ProductSort, QuoteCart,
};
use domain::{Cart, CheckoutRequest, ProductVariantId, ShippingAddress};
use infrastructure::repositories::ProductRepository;
use sha2::{Digest, Sha256};
use sqlx::PgPool;

async fn seed(pool: &PgPool) {
    sqlx::raw_sql(include_str!("../../../scripts/seed_dev.sql"))
        .execute(pool)
        .await
        .expect("development seed should load");
}

#[sqlx::test(migrations = "../infrastructure/migrations")]
async fn catalog_supports_combined_filters_and_pagination(pool: PgPool) {
    seed(&pool).await;
    let repository = ProductRepository::new(pool);
    let page = repository
        .list_products_page(&ProductQuery {
            search: Some("kamera".to_owned()),
            category_slug: Some("elektronik".to_owned()),
            min_price: Some(100_000),
            max_price: Some(10_000_000),
            available_only: true,
            sort: ProductSort::PriceAsc,
            page: 1,
            per_page: 2,
        })
        .await
        .expect("catalog query should work");

    assert!(page.total_items >= 1);
    assert!(page.items.len() <= 2);
    assert!(
        page.items
            .windows(2)
            .all(|items| items[0].price_idr <= items[1].price_idr)
    );
    assert!(page.items.iter().all(|product| product.is_available));
}

#[sqlx::test(migrations = "../infrastructure/migrations")]
async fn catalog_parameterizes_search_and_hides_inactive_products(pool: PgPool) {
    seed(&pool).await;
    let repository = ProductRepository::new(pool.clone());
    let injection = repository
        .list_products_page(&ProductQuery {
            search: Some("' OR 1=1 --".to_owned()),
            page: 1,
            per_page: 24,
            ..ProductQuery::default()
        })
        .await
        .expect("search query should remain safe");
    assert_eq!(injection.total_items, 0);

    let inactive_slug: String =
        sqlx::query_scalar("SELECT slug FROM products ORDER BY slug LIMIT 1")
            .fetch_one(&pool)
            .await
            .expect("seed product should exist");
    sqlx::query("UPDATE products SET is_active = false WHERE slug = $1")
        .bind(&inactive_slug)
        .execute(&pool)
        .await
        .expect("product should be deactivated");
    assert!(
        repository
            .get_product_detail(&inactive_slug)
            .await
            .expect("detail query should work")
            .is_none()
    );
}

#[sqlx::test(migrations = "../infrastructure/migrations")]
async fn cart_quote_uses_current_price_and_reports_stock_changes(pool: PgPool) {
    seed(&pool).await;
    let (variant_id, price): (uuid::Uuid, i64) = sqlx::query_as(
        "SELECT pv.id, COALESCE(pv.price_override, p.base_price) FROM product_variants pv JOIN products p ON p.id = pv.product_id WHERE pv.is_active AND pv.stock_quantity > 0 LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .expect("seed variant should exist");
    let repository = ProductRepository::new(pool.clone());
    let mut cart = Cart::default();
    cart.add_variant(ProductVariantId(variant_id), 1, Some(price))
        .expect("cart item should be valid");
    sqlx::query("UPDATE product_variants SET price_override = $2 WHERE id = $1")
        .bind(variant_id)
        .bind(price + 1_000)
        .execute(&pool)
        .await
        .expect("price update should work");
    let quote = QuoteCart::new(ProductRepository::new(pool.clone()))
        .execute(cart.clone())
        .await
        .expect("cart quote should work");
    assert_eq!(quote.items.len(), 1);
    assert_eq!(quote.subtotal_idr, price + 1_000);
    assert!(
        quote
            .issues
            .iter()
            .any(|issue| matches!(issue.kind, application::CartIssueKind::PriceChanged))
    );
    sqlx::query("UPDATE product_variants SET stock_quantity = 0 WHERE id = $1")
        .bind(variant_id)
        .execute(&pool)
        .await
        .expect("stock update should work");
    let quote = QuoteCart::new(repository)
        .execute(cart)
        .await
        .expect("cart quote should work");
    assert_eq!(quote.items.len(), 0);
    assert_eq!(quote.issues.len(), 1);
}

fn checkout_request(
    variant_id: uuid::Uuid,
    idempotency_key: &str,
    quantity: i32,
) -> CheckoutRequest {
    let mut cart = Cart::default();
    cart.add_variant(ProductVariantId(variant_id), quantity, None)
        .expect("fixture quantity should be valid");
    CheckoutRequest {
        cart,
        full_name: "Pembeli Uji".to_owned(),
        email: "pembeli@example.com".to_owned(),
        phone: "08123456789".to_owned(),
        shipping_address: ShippingAddress {
            province: "Jawa Barat".to_owned(),
            city: "Bandung".to_owned(),
            district: "Coblong".to_owned(),
            postal_code: "40132".to_owned(),
            full_address: "Jalan Uji Nomor 1".to_owned(),
        },
        order_notes: Some("Tinggalkan di resepsionis".to_owned()),
        idempotency_key: idempotency_key.to_owned(),
    }
}

#[sqlx::test(migrations = "../infrastructure/migrations")]
async fn checkout_is_atomic_idempotent_and_releases_stock(pool: PgPool) {
    seed(&pool).await;
    let variant_id: uuid::Uuid =
        sqlx::query_scalar("SELECT id FROM product_variants WHERE stock_quantity > 0 LIMIT 1")
            .fetch_one(&pool)
            .await
            .expect("variant should exist");
    let repository = ProductRepository::new(pool.clone());
    let request = checkout_request(variant_id, "idempotency-success-1", 1);
    let result = repository
        .create_order_atomic(&request)
        .await
        .expect("checkout should succeed");
    assert!(result.order_number.starts_with("ORD-"));
    assert!(
        repository
            .find_private_order(&result.order_number, &"0".repeat(64))
            .await
            .expect("private lookup should work")
            .is_none()
    );
    let stock: i32 =
        sqlx::query_scalar("SELECT stock_quantity FROM product_variants WHERE id = $1")
            .bind(variant_id)
            .fetch_one(&pool)
            .await
            .expect("stock should exist");
    assert_eq!(stock, 24);
    assert!(repository.create_order_atomic(&request).await.is_err());
    let token_hash = format!("{:x}", Sha256::digest(result.access_token.as_bytes()));
    assert!(
        repository
            .cancel_order_with_token(&result.order_number, &token_hash)
            .await
            .expect("cancel should work")
    );
    assert!(
        repository
            .cancel_order_with_token(&result.order_number, &token_hash)
            .await
            .expect("repeated cancel should be safe")
    );
    let restored: i32 =
        sqlx::query_scalar("SELECT stock_quantity FROM product_variants WHERE id = $1")
            .bind(variant_id)
            .fetch_one(&pool)
            .await
            .expect("stock should exist");
    assert_eq!(restored, 25);
}

#[sqlx::test(migrations = "../infrastructure/migrations")]
async fn checkout_rolls_back_when_stock_is_insufficient(pool: PgPool) {
    seed(&pool).await;
    let variant_id: uuid::Uuid = sqlx::query_scalar("SELECT id FROM product_variants LIMIT 1")
        .fetch_one(&pool)
        .await
        .expect("variant should exist");
    sqlx::query("UPDATE product_variants SET stock_quantity = 0 WHERE id = $1")
        .bind(variant_id)
        .execute(&pool)
        .await
        .expect("stock update should work");
    let result = ProductRepository::new(pool.clone())
        .create_order_atomic(&checkout_request(variant_id, "idempotency-stock-1", 1))
        .await;
    assert!(result.is_err());
    let order_count: i64 = sqlx::query_scalar("SELECT count(*) FROM orders")
        .fetch_one(&pool)
        .await
        .expect("order count should work");
    assert_eq!(order_count, 0);
}
