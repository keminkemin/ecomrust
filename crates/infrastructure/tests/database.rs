use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test(migrations = "../infrastructure/migrations")]
async fn migration_creates_expected_tables(pool: PgPool) {
    let table_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM information_schema.tables WHERE table_schema = 'public' AND table_name = ANY($1)",
    )
    .bind(vec![
        "admin_users", "categories", "products", "product_variants", "product_images",
        "inventory_movements", "orders", "order_items", "order_status_history", "sessions",
        "store_settings", "banners", "content_pages",
    ])
    .fetch_one(&pool)
    .await
    .expect("schema query should work");

    assert_eq!(table_count, 13);
}

#[sqlx::test(migrations = "../infrastructure/migrations")]
async fn constraints_protect_product_data(pool: PgPool) {
    let category_id = Uuid::new_v4();
    sqlx::query("INSERT INTO categories (id, name, slug) VALUES ($1, 'Elektronik', 'elektronik')")
        .bind(category_id)
        .execute(&pool)
        .await
        .expect("category insert should work");

    let duplicate =
        sqlx::query("INSERT INTO categories (name, slug) VALUES ('Duplikat', 'elektronik')")
            .execute(&pool)
            .await;
    assert!(duplicate.is_err());

    let negative_price = sqlx::query("INSERT INTO products (category_id, name, slug, sku, base_price) VALUES ($1, 'Produk Uji', 'produk-uji', 'SKU-UJI', -1)")
        .bind(category_id)
        .execute(&pool)
        .await;
    assert!(negative_price.is_err());
}

#[sqlx::test(migrations = "../infrastructure/migrations")]
async fn seed_data_loads_and_is_repeatable(pool: PgPool) {
    let seed = include_str!("../../../scripts/seed_dev.sql");
    sqlx::raw_sql(seed)
        .execute(&pool)
        .await
        .expect("development seed should load");
    sqlx::raw_sql(seed)
        .execute(&pool)
        .await
        .expect("development seed should be repeatable");

    let category_count: i64 = sqlx::query_scalar("SELECT count(*) FROM categories")
        .fetch_one(&pool)
        .await
        .expect("category count should work");
    let product_count: i64 = sqlx::query_scalar("SELECT count(*) FROM products")
        .fetch_one(&pool)
        .await
        .expect("product count should work");
    assert_eq!(category_count, 5);
    assert_eq!(product_count, 20);
}
