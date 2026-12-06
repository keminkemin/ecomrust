CREATE EXTENSION IF NOT EXISTS pg_trgm;

CREATE INDEX products_name_search_idx
    ON products USING GIN (name gin_trgm_ops)
    WHERE is_active;

CREATE INDEX products_sku_search_idx
    ON products (sku)
    WHERE is_active;

CREATE INDEX product_variants_available_idx
    ON product_variants (product_id, stock_quantity)
    WHERE is_active AND stock_quantity > 0;
