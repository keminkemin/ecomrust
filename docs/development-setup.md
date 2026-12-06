# Pengaturan Pengembangan

## Docker

```bash
docker compose up -d postgres
docker compose ps
docker compose exec -T postgres pg_isready -U ecommerce -d ecommerce
docker compose exec -T postgres psql -U ecommerce -d ecommerce -tAc "SELECT 1;"
docker compose build rust-dev
docker compose run --rm rust-dev cargo check --workspace
docker compose run --rm rust-dev cargo clippy --workspace --all-targets -- -D warnings
docker compose run --rm rust-dev cargo test --workspace
```

`rust-dev` memakai Rust stable 1.100.1, rustfmt, Clippy, target WASM,
cargo-leptos, Node/Tailwind, dan PostgreSQL client. Cache Cargo disimpan di
named volumes. Port HTTP host default `3001`, sedangkan proses dalam container
mendengarkan `3000`; ubah dengan `RUST_DEV_HTTP_PORT` bila perlu.

PostgreSQL diakses dari container dengan `postgres:5432`. Jangan menjalankan
`docker compose down -v` atau menghapus `postgres_data` pada environment yang
berisi data.

## Build Leptos

```bash
docker compose run --rm rust-dev cargo build -p server --features ssr
docker compose run --rm rust-dev cargo build -p app --features hydrate --target wasm32-unknown-unknown
docker compose run --rm rust-dev cargo leptos watch
```

Untuk setup lokal, salin `.env.example` menjadi `.env`, lalu jalankan
`npm install` dan `cargo leptos watch` setelah Rust/cargo-leptos tersedia.
