# Arsitektur Awal E-Commerce

Status: rancangan awal, belum merupakan implementasi.

## Sasaran dan batasan

Aplikasi ini adalah toko online single-store untuk pelanggan Indonesia dengan
server-rendered HTML melalui Leptos SSR dan interaksi terhidrasi di browser.
Axum menjadi HTTP server, Tokio runtime, PostgreSQL sebagai sumber data utama,
dan SQLx sebagai lapisan akses database. Bahasa aplikasi dan logika browser
adalah Rust. Tailwind CSS digunakan untuk presentasi responsif.

Keputusan penting:

- Nominal disimpan sebagai `i64` integer dalam satuan Rupiah (IDR).
- Timestamp disimpan dalam UTC; konversi ke Asia/Jakarta hanya pada boundary
  presentasi.
- Sesi autentikasi dikelola server dan disimpan di PostgreSQL.
- Pembayaran dan stok diproses dalam transaksi database yang atomik.
- Semua teks customer-facing menggunakan Bahasa Indonesia.

## Struktur workspace

```text
.
├── Cargo.toml                 # workspace manifest
├── crates/
│   ├── domain/                # aturan bisnis murni
│   ├── application/           # use case dan port
│   ├── infrastructure/        # adapter PostgreSQL, sesi, storage
│   ├── shared/                # tipe/DTO aman lintas boundary
│   ├── app/                   # Leptos UI, SSR, hydration
│   └── server/                # Axum dan composition root
├── crates/infrastructure/migrations/ # migrasi SQLx versioned
├── tests/                     # integration test lintas crate
├── e2e/                       # Playwright browser tests
└── docs/
    ├── architecture.md
    └── database/erd.md
```

Dependency flow yang diizinkan:

```text
domain  ←  application  ←  infrastructure
   ↑           ↑                ↑
 shared  ←   app         ←     server
```

Diagram tersebut menunjukkan arah konsep, bukan keharusan setiap crate
bergantung langsung pada semua crate di sebelah kanan. `domain` tidak boleh
mengetahui Axum, SQLx, Leptos, atau detail runtime. `application` bergantung
pada abstraksi/port dan tidak pada UI. `server` merakit implementasi konkret.

## Tanggung jawab crate

### `domain`

Berisi entity seperti produk, keranjang, pesanan, pelanggan, dan inventori;
strongly typed ID; value object; enum status; invariant; serta aturan bisnis
yang dapat diuji tanpa network atau database. Error domain harus eksplisit dan
tidak mengandung detail HTTP atau SQL.

### `application`

Berisi use case seperti katalog, keranjang, checkout, autentikasi, dan
administrasi toko. Repository interface dan service port didefinisikan di sini
ketika dibutuhkan untuk testability. Use case mengatur urutan validasi,
otorisasi berbasis konteks, dan unit kerja bisnis; adapter database tetap di
infrastructure.

### `infrastructure`

Mengimplementasikan repository SQLx, migrasi, transaction boundary, Argon2id,
server-side session store PostgreSQL, object/file storage, dan adapter eksternal.
Query harus berparameter. Integrasi CRM, payment gateway, dan shipping provider
disiapkan sebagai port/adapter terpisah agar provider tidak bocor ke domain.

### `shared`

Berisi DTO serializable, tipe aman yang memang diperlukan pada boundary server
dan browser, serta kontrak error publik yang tidak membocorkan detail internal.
Jangan menaruh secret, kredensial, atau data privat yang tidak diperlukan UI.

### `app`

Berisi komponen Leptos, route view, form, loading/error state, SSR, dan
hydration. Komponen hanya mempresentasikan state dan memanggil boundary yang
disediakan aplikasi/server; komponen tidak mengambil keputusan authorization.
Markup harus semantic, keyboard-accessible, dan responsif.

### `server`

Berisi Axum router, extractor, middleware, session/CSRF context, request size
limit, rate limiting, tracing, konfigurasi, dan composition root. Handler tipis:
parse request, panggil use case, lalu petakan hasil ke response HTTP. Semua
mutasi terautentikasi melakukan validasi server dan pemeriksaan CSRF.

## Alur request utama

1. Request masuk ke Axum melalui limit ukuran request, tracing, dan rate limit.
2. Middleware memuat sesi server dan konteks keamanan tanpa mengirim secret ke
   frontend.
3. Handler memvalidasi path/query/body menggunakan tipe request dan `validator`.
4. Handler memanggil use case pada `application` dengan actor/context yang
   sudah terautentikasi.
5. Use case menjalankan aturan domain dan repository port.
6. Adapter infrastructure menjalankan query parameterized dan transaksi bila
   operasi mengubah uang atau stok.
7. Hasil dipetakan ke DTO aman atau view SSR; error internal dipetakan ke pesan
   Bahasa Indonesia yang sesuai tanpa membocorkan detail.

## Keamanan minimum

- Password di-hash dengan Argon2id; password plaintext tidak pernah disimpan
  atau dicatat.
- Cookie sesi bersifat aman sesuai deployment (HttpOnly, Secure pada HTTPS,
  SameSite yang sesuai), dengan rotasi/invalidation sesi saat diperlukan.
- CSRF token wajib untuk authenticated mutation.
- Authorization dicek ulang pada server untuk setiap resource dan aksi admin.
- Rate limiting dan request size limit diterapkan pada endpoint yang relevan.
- Upload memvalidasi ukuran, MIME, ekstensi, isi, dan nama; URL eksternal
  divalidasi serta tidak dipercaya sebagai HTML/script.
- Logging `tracing` menggunakan field terstruktur dan redaction data sensitif.
- Secret hanya disuplai saat runtime; tidak pernah dikompilasi ke WASM.
- Data pelanggan privat hanya dikembalikan kepada actor yang berwenang.

## Data dan transaksi

Model database minimal akan mencakup pelanggan, credential, sesi, produk,
inventory, cart, order, order item, dan audit/event yang dibutuhkan. Skema
final harus ditentukan bersama use case sebelum implementasi.

Checkout harus mengunci/memvalidasi stok dan membuat perubahan order/financial
state dalam transaction boundary yang jelas. Idempotency dan status transition
untuk callback pembayaran harus dirancang sebelum payment gateway diaktifkan.

## Pengujian dan deployment

- Unit test domain/application: aturan harga, stok, status transition, validasi,
  dan authorization context.
- Integration test: repository SQLx, migrasi, session store, transaksi, dan
  endpoint Axum menggunakan PostgreSQL.
- E2E Playwright: katalog, cart, checkout, login/logout, aksesibilitas dasar,
  dan jalur error penting.
- Docker Compose menyediakan layanan lokal yang diperlukan, tanpa memasukkan
  secret produksi ke image atau repository.
- CI wajib menjalankan `cargo fmt --all -- --check`, Clippy dengan warnings
  denied, test workspace, build target relevan, dan E2E pada environment
  terisolasi.

## Keputusan yang masih terbuka

- Pilihan provider pembayaran dan shipping Indonesia.
- Strategi object storage dan pemrosesan gambar produk.
- Detail role admin/operator dan kebijakan audit.
- Strategi deployment, observability, backup PostgreSQL, dan retention data.
- Kontrak idempotency untuk checkout serta webhook provider.
