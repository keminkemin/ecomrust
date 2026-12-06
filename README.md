# Rust E-Commerce

Workspace awal e-commerce single-store untuk pasar Indonesia menggunakan Rust,
Leptos SSR/hydration, Axum, Tokio, PostgreSQL, dan SQLx.

## Prasyarat

- Rust stable dan target `wasm32-unknown-unknown` (lihat `rust-toolchain.toml`)
- Docker Compose
- Node.js dan npm, untuk Tailwind CSS
- `cargo-leptos`: `cargo install --locked cargo-leptos`

## Menjalankan PostgreSQL

```bash
docker compose up -d postgres
docker compose ps
```

Salin `.env.example` menjadi `.env`, lalu ubah `SESSION_SECRET` untuk
development lokal. Jangan commit `.env` atau secret produksi.

## Menjalankan server

```bash
npm install
npm run tailwind:build
cargo run -p server
```

Buka <http://127.0.0.1:3000>. Endpoint <http://127.0.0.1:3000/health>
menjalankan query `SELECT 1` terhadap PostgreSQL dan mengembalikan `ok` jika
database tersedia.

## Migrasi dan seed database

Migrasi dijalankan melalui SQLx migrator yang tersedia di crate
`infrastructure`. Dengan SQLx CLI terpasang:

```bash
sqlx database create
sqlx migrate run --source crates/infrastructure/migrations
psql "$DATABASE_URL" -f scripts/seed_dev.sql
```

ERD, aturan foreign key, snapshot order, dan kebijakan reservation inventory
ada di [docs/database/erd.md](docs/database/erd.md).

Untuk workflow Leptos SSR/hydration, gunakan `leptos.toml`:

```bash
cargo leptos watch
```

Konfigurasi ini menghasilkan bundle browser dengan feature `hydrate` dan server
dengan feature `ssr`. `cargo run -p server` tetap tersedia untuk menjalankan
server Axum secara langsung.

## Pemeriksaan lokal

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo check --workspace --all-targets --all-features
```

Task ini menyiapkan fondasi aplikasi, katalog publik, keranjang guest, dan
checkout manual; autentikasi admin dan integrasi provider belum diimplementasikan.

## Storefront

Storefront Leptos berada di `crates/app` dan mengambil katalog aktif melalui
server function serta repository SQLx. Jalankan `cargo leptos watch` untuk
melihat SSR dan hydration dengan Tailwind. Route publik katalog:

- `/products` mendukung `q`, `category`, `min_price`, `max_price`, `available`,
  `sort`, `page`, dan `per_page`.
- `/products/{slug}` menampilkan detail, galeri gambar, varian, dan stok.
- `/categories/{slug}` menampilkan produk aktif pada kategori tersebut.

Query katalog dibatasi di application service, menggunakan SQL berparameter,
dan hanya menampilkan produk/varian aktif. Keranjang guest tersedia di
`/keranjang`, tersimpan di `localStorage` setelah hydration, dan selalu meminta
quotation server untuk harga, stok, serta subtotal terkini. Checkout dan
administrasi belum termasuk.

## Checkout tamu

Route `/checkout` menerima data pelanggan dan alamat pengiriman dalam Bahasa
Indonesia. Biaya pengiriman tetap dibaca dari `store_settings.shipping_fee_idr`.
Checkout menggunakan transfer bank manual, membuat order berstatus
`pending_payment`, dan mencadangkan stok dalam satu transaksi PostgreSQL.
Harga, stok, total, serta ketersediaan varian selalu dihitung ulang di server.
Pembayaran tidak diproses otomatis; instruksi transfer dan konfirmasi admin
menjadi bagian dari alur manual.

## Pengembangan Docker

Gunakan service `rust-dev` di Windows untuk Rust stable 1.100.1, rustfmt,
Clippy, WASM, cargo-leptos, Node/Tailwind, dan PostgreSQL client:

```bash
docker compose build rust-dev
docker compose run --rm rust-dev cargo check --workspace
docker compose run --rm rust-dev cargo leptos watch
```

Buka `http://127.0.0.1:3001` (ubah dengan `RUST_DEV_HTTP_PORT`). PostgreSQL
diakses dari container melalui `postgres:5432`. Jangan menghapus volume
`postgres_data`; detail setup ada di [docs/development-setup.md](docs/development-setup.md).
