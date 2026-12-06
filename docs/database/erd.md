# ERD Database

Semua timestamp memakai `TIMESTAMPTZ` dan disimpan dalam UTC. Nominal IDR
memakai `BIGINT`. Produk dan kategori tidak dihapus secara fisik pada operasi
normal; `is_active` menjadi mekanisme soft-delete. FK produk ke kategori memakai
`ON DELETE SET NULL`, sedangkan varian/gambar dan inventory memakai `RESTRICT`
agar histori tidak hilang.

```mermaid
erDiagram
    ADMIN_USERS ||--o{ SESSIONS : owns
    ADMIN_USERS ||--o{ ORDER_STATUS_HISTORY : acts
    CATEGORIES ||--o{ PRODUCTS : groups
    PRODUCTS ||--o{ PRODUCT_VARIANTS : has
    PRODUCTS ||--o{ PRODUCT_IMAGES : displays
    PRODUCT_VARIANTS ||--o{ INVENTORY_MOVEMENTS : records
    ORDERS ||--|{ ORDER_ITEMS : contains
    ORDERS ||--o{ ORDER_STATUS_HISTORY : tracks
    PRODUCT_VARIANTS o|--o{ ORDER_ITEMS : references

    ADMIN_USERS {
        uuid id PK
        text email UK
        text role
        timestamptz created_at
    }
    CATEGORIES {
        uuid id PK
        text slug UK
        boolean is_active
    }
    PRODUCTS {
        uuid id PK
        uuid category_id FK
        text slug UK
        text sku UK
        bigint base_price
        boolean is_active
    }
    PRODUCT_VARIANTS {
        uuid id PK
        uuid product_id FK
        text sku UK
        jsonb attributes
        integer stock_quantity
    }
    PRODUCT_IMAGES {
        uuid id PK
        uuid product_id FK
        text image_url
        integer sort_order
    }
    INVENTORY_MOVEMENTS {
        uuid id PK
        uuid variant_id FK
        integer quantity_change
        text reason
        timestamptz created_at
    }
    ORDERS {
        uuid id PK
        text order_number UK
        text idempotency_key UK
        bigint total
        text status
        text payment_status
    }
    ORDER_ITEMS {
        uuid id PK
        uuid order_id FK
        uuid variant_id FK
        text product_name_snapshot
        bigint unit_price
        integer quantity
        bigint line_total
    }
    ORDER_STATUS_HISTORY {
        uuid id PK
        uuid order_id FK
        uuid actor_admin_id FK
        text new_status
    }
    SESSIONS {
        uuid id PK
        uuid admin_user_id FK
        timestamptz expires_at
        jsonb session_data
    }
```

## Kebijakan inventory reservation

`stock_quantity` adalah stok tersedia, bukan stok yang sedang dipesan. Setiap
reservasi, pelepasan, penjualan, retur, atau penyesuaian harus dilakukan dalam
transaksi yang mengunci baris `product_variants` (`SELECT ... FOR UPDATE`),
memastikan stok tidak menjadi negatif, mengubah `stock_quantity`, lalu menulis
`inventory_movements` dengan `reason` yang sesuai. Tidak ada penghapusan
movement; koreksi dibuat sebagai movement baru. Implementasi checkout dan
reservation belum termasuk Task 02.

## Migrasi dan seed

- `crates/infrastructure/migrations/0001_initial_schema.sql` membuat skema dan
  index dari database kosong.
- `scripts/seed_dev.sql` mengisi lima kategori, dua puluh produk, varian,
  gambar placeholder, settings, banner, dan halaman konten. Script aman
  dijalankan ulang di development.
- Migrasi bersifat append-only. Perubahan berikutnya harus memakai file baru
  dengan nomor versi lebih tinggi dan tidak boleh menghapus data existing.

Migrasi `0003_checkout_workflow.sql` menambahkan `order_notes`, status
`pending_payment`, dan indeks batas waktu pembayaran. Saat checkout, varian
dikunci dengan `SELECT ... FOR UPDATE` dalam urutan UUID, stok dikurangi, order
dan snapshot item dibuat, serta inventory movement `reservation` ditulis dalam
transaksi yang sama. Pembatalan atau expiry memakai movement `release` yang
idempotent.

## Katalog dan pencarian

Katalog publik hanya membaca produk aktif dan kategori aktif. Query mendukung
pencarian nama/SKU, kategori, rentang harga, ketersediaan, sorting deterministik,
dan pagination berbasis `LIMIT/OFFSET`. Migrasi `0002_catalog_search_indexes.sql`
menambahkan indeks trigram PostgreSQL untuk nama produk, indeks SKU aktif, dan
indeks partial untuk varian yang tersedia. Semua nilai pencarian dan filter
dikirim sebagai bind parameter SQLx.
