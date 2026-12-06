# Panduan Kontribusi Agen

## Tujuan proyek

Proyek ini adalah situs e-commerce single-store untuk pasar Indonesia. Semua
fitur harus mempertahankan batas arsitektur, keamanan, aksesibilitas, dan
lokalisasi yang dijelaskan dalam [dokumentasi arsitektur](docs/architecture.md).

## Aturan umum

- Gunakan Rust stable, edition 2024, dengan workspace Cargo modular.
- Seluruh teks yang terlihat pelanggan harus menggunakan Bahasa Indonesia.
- Gunakan nilai integer untuk nominal Rupiah (IDR); jangan gunakan `f32` atau
  `f64` untuk uang.
- Gunakan waktu UTC untuk penyimpanan dan Asia/Jakarta untuk tampilan pengguna.
- Domain tidak boleh bergantung pada Axum, SQLx, Leptos, Tokio, atau detail
  infrastruktur.
- Letakkan aturan bisnis pada `domain` dan `application`, bukan pada handler
  HTTP atau komponen UI.
- Validasi semua input tidak tepercaya di server dan gunakan query SQL
  berparameter.
- Jangan menggunakan `unwrap()` atau `expect()` pada jalur request. Hindari
  `unsafe`; jika benar-benar diperlukan, dokumentasikan alasan dan batasannya.
- Jangan mencatat password, token sesi, data pembayaran sensitif, atau data
  pribadi pelanggan yang tidak diperlukan.
- Gunakan transaksi untuk operasi finansial dan inventori.
- Otorisasi harus ditegakkan di server; status UI tidak pernah menjadi kontrol
  akses.

## Struktur workspace yang direncanakan

- `crates/domain`: entitas, value object, ID bertipe, enum, dan aturan bisnis
  murni.
- `crates/application`: use case, port/repository interface, DTO internal, dan
  orkestrasi transaksi bisnis.
- `crates/infrastructure`: PostgreSQL/SQLx, migrasi, repository, storage, dan
  sesi server.
- `crates/shared`: tipe aman dan DTO yang boleh dibagi antara server dan UI.
- `crates/app`: Leptos SSR/hydration, komponen, routing UI, dan presentasi.
- `crates/server`: Axum, middleware, konfigurasi, wiring dependency, dan
  composition root.

## Alur kerja setiap task

1. Baca `AGENTS.md`, dokumentasi terkait, dan status repository.
2. Identifikasi dependensi task dan perubahan yang sudah ada.
3. Buat rencana implementasi singkat sebelum mengubah kode.
4. Kerjakan hanya task yang diminta; jangan mengimplementasikan task lanjutan.
5. Tambahkan atau perbarui unit/integration test yang relevan.
6. Jalankan pemeriksaan berikut bila proyek sudah memiliki targetnya:

   ```text
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets --all-features -- -D warnings
   cargo test --workspace --all-features
   ```

7. Build target yang relevan dan jalankan Playwright untuk perubahan UI.
8. Perbarui dokumentasi dan laporkan perintah beserta hasil aktualnya.
9. Jika perintah tidak dapat dijalankan, jelaskan penyebabnya; jangan
   mengarang hasil.

## Standar pengujian dan keamanan

- Uji aturan bisnis tanpa database atau framework web.
- Uji repository dan transaksi menggunakan PostgreSQL yang terisolasi.
- Uji authorization, validasi, CSRF, rate limit, dan batas ukuran request pada
  level server.
- Gunakan Playwright untuk alur pelanggan penting dan pemeriksaan aksesibilitas
  dasar.
- Secret hanya berasal dari konfigurasi runtime/secret manager, tidak dari
  source code atau WASM frontend.
- Perubahan skema database harus memiliki migrasi SQLx yang dapat diulang dalam
  lingkungan baru dan kompatibel dengan deployment.

## Status proyek saat ini

Workspace Rust dan fondasi server tersedia. Task database telah menambahkan
migrasi SQLx awal, entitas domain, repository kategori/produk, seed development,
dan fixture test database. Task storefront telah menambahkan UI Leptos SSR /
hydration, komponen aksesibel, routing publik, dan katalog aktif dari database.
Checkout tamu telah menambahkan validasi, transaksi order, reservasi stok,
quotation pembayaran manual, dan private order access. Administrasi belum
diimplementasikan.
