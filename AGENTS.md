# Panduan Kontribusi Agen

## Tujuan proyek

Proyek ini adalah situs e-commerce single-store untuk pasar Indonesia. Aplikasi
ditargetkan sebagai monolit Rust yang ringan untuk VPS 1 vCPU / 1 GB RAM, dengan
server-side rendering dan progressive enhancement. Semua fitur harus
mempertahankan batas arsitektur, keamanan, aksesibilitas, dan lokalisasi yang
dijelaskan dalam [dokumentasi arsitektur](docs/architecture.md).

## Arsitektur dan stack

- Gunakan Rust stable dan edition 2024 dalam workspace Cargo modular.
- Gunakan Axum dan Tokio hanya pada lapisan server/infrastruktur yang sesuai.
- Gunakan Askama untuk server-side HTML rendering dan HTMX untuk progressive
  enhancement; halaman penting dan form harus tetap dapat digunakan tanpa
  JavaScript.
- Leptos SSR, hydration, dan seluruh kebutuhan build WebAssembly tidak lagi
  digunakan.
- Gunakan Tailwind CSS untuk styling. Node.js hanya diperlukan pada lingkungan
  build yang memang membutuhkan Tailwind, bukan pada VPS produksi.
- Gunakan SQLite melalui SQLx sebagai database runtime. Aktifkan WAL mode dan
  konfigurasi koneksi secara tepat untuk deployment single-instance.
- Gunakan Caddy sebagai reverse proxy/TLS terminator.
- Gunakan Docker multi-stage build: kompilasi dan asset build dilakukan di
  tahap build, sedangkan image runtime tidak memerlukan Rust, Cargo, atau
  Node.js.
- Pertahankan batas modular berikut:
  - `crates/domain`: entitas, value object, ID bertipe, enum, dan aturan bisnis
    murni.
  - `crates/application`: use case, port/repository interface, DTO internal,
    dan orkestrasi transaksi bisnis.
  - `crates/infrastructure`: SQLx/SQLite, migrasi, repository, storage, dan
    sesi server.
  - `crates/shared`: tipe aman dan DTO yang boleh dibagi antara server dan UI.
  - `crates/app`: template Askama, view model, komponen presentasi, routing
    halaman, dan interaksi HTMX yang tidak memindahkan aturan bisnis ke UI.
  - `crates/server`: Axum, middleware, konfigurasi, wiring dependency, dan
    composition root.
- Domain dan application tidak boleh bergantung pada Axum, SQLx, Askama,
  HTMX, Tailwind, Tokio, atau detail infrastruktur.
- Pertahankan port/interface agar CRM, payment gateway, dan shipping provider
  dapat ditambahkan tanpa memindahkan aturan bisnis ke handler.
- Refactoring harus mempertahankan fungsi yang ada dan tidak menghapus data
  database. Migrasi SQLite harus aman untuk database baru maupun data yang
  sudah ada; jangan menghapus atau merusak migrasi PostgreSQL/data lama tanpa
  rencana migrasi eksplisit dan persetujuan task.

## Aturan umum

- Seluruh teks yang terlihat pelanggan harus menggunakan Bahasa Indonesia.
- Gunakan nilai integer untuk nominal Rupiah (IDR); jangan gunakan `f32` atau
  `f64` untuk uang.
- Gunakan waktu UTC untuk penyimpanan dan Asia/Jakarta untuk tampilan pengguna.
- Letakkan aturan bisnis pada `domain` dan `application`, bukan pada handler
  HTTP, template, atau komponen UI.
- Validasi semua input tidak tepercaya di server dan gunakan query SQL
  berparameter.
- Jangan menggunakan `unwrap()` atau `expect()` pada jalur request. Hindari
  `unsafe`; jika benar-benar diperlukan, dokumentasikan alasan dan batasannya.
- Jangan mencatat password, token sesi, data pembayaran sensitif, atau data
  pribadi pelanggan yang tidak diperlukan.
- Gunakan transaksi untuk operasi finansial dan inventori.
- Otorisasi harus ditegakkan di server; status UI atau atribut HTMX tidak pernah
  menjadi kontrol akses.
- Pertahankan perlindungan CSRF, rate limit, batas ukuran request, validasi
  redirect, cookie/session yang aman, dan header keamanan.
- Secret hanya berasal dari konfigurasi runtime/secret manager; jangan pernah
  menaruh secret di source code, template, asset frontend, atau image Docker.
- Jangan menambah dependency tanpa alasan yang jelas. Jangan melakukan upgrade
  massal atau perubahan bisnis yang tidak diminta.

## Alur kerja setiap task

1. Baca `AGENTS.md`, dokumentasi terkait, dan status repository sebelum
   mengubah file.
2. Identifikasi dependensi task, perubahan lokal yang sudah ada, dan risiko
   kompatibilitas data.
3. Buat rencana implementasi singkat sebelum mengubah kode.
4. Kerjakan hanya task yang diminta; jangan mengimplementasikan task lanjutan
   atau fitur bisnis yang tidak terkait.
5. Gunakan kembali kode dan abstraksi yang masih sesuai. Pertahankan Git
   history; jangan menghapus atau mereset perubahan pengguna.
6. Tambahkan atau perbarui unit/integration test yang relevan.
7. Validasi bertahap setelah perubahan. Bila target tersedia, jalankan:

   ```text
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets --all-features -- -D warnings
   cargo test --workspace --all-features
   ```

8. Untuk perubahan database, jalankan migrasi dan test repository/transaksi
   terhadap SQLite terisolasi, termasuk verifikasi WAL dan kompatibilitas data
   yang ada.
9. Untuk perubahan UI, build target yang relevan dan jalankan Playwright untuk
   alur penting serta pemeriksaan aksesibilitas dasar. Verifikasi pula alur
   tanpa JavaScript untuk navigasi dan form esensial.
10. Untuk perubahan image/deployment, validasi Docker multi-stage, image runtime
    minimal, health check, konfigurasi Caddy, dan bahwa runtime tidak memiliki
    kebutuhan Rust/Cargo/Node.js.
11. Perbarui dokumentasi bila arsitektur atau workflow berubah dan laporkan
    setiap perintah beserta hasil aktualnya.
12. Jika perintah tidak dapat dijalankan, jelaskan penyebabnya; jangan
    mengarang hasil atau menyatakan validasi berhasil.
13. Berhenti setelah task yang ditugaskan selesai.

## Standar pengujian dan kualitas

- Uji aturan bisnis tanpa database atau framework web.
- Uji repository, migrasi, transaksi, locking, dan konkurensi SQLite pada
  database terisolasi.
- Uji authorization, validasi, CSRF, rate limit, dan batas ukuran request pada
  level server.
- Uji response HTML Askama, progressive enhancement HTMX, fallback tanpa JS,
  serta aksesibilitas dasar dengan Playwright.
- Pastikan error handling tidak membocorkan detail database, secret, atau data
  pribadi.
- Perubahan skema database harus memiliki migrasi SQLx yang dapat dijalankan
  pada lingkungan baru, aman terhadap data yang ada, dan kompatibel dengan
  deployment.
- Uji resource-conscious behavior yang relevan untuk 1 vCPU / 1 GB RAM:
  connection pool kecil, payload terbatas, tidak ada runtime WASM, dan tidak
  ada proses build pada container produksi.

## Status proyek saat ini

Workspace Rust dan fondasi server tersedia. Fitur yang sudah ada meliputi
migrasi SQLx awal, entitas domain, repository kategori/produk, seed development,
fixture test database, UI storefront Leptos SSR/hydration, routing publik,
katalog aktif dari database, checkout tamu dengan validasi/transaksi order,
reservasi stok, quotation pembayaran manual, dan private order access.

Target refactoring berikutnya adalah memindahkan presentasi ke Askama + HTMX,
menghapus Leptos SSR/hydration dan kebutuhan WebAssembly, mengganti runtime
PostgreSQL dengan SQLite WAL, serta menyiapkan build Docker multi-stage dan
Caddy. Administrasi belum diimplementasikan. Status ini tidak memberi izin
untuk mengerjakan refactoring tersebut kecuali diminta oleh task yang sedang
berjalan.
