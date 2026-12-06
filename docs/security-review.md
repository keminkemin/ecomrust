# Security review Task 11

## Temuan high

### SEC-001 — Token akses order berada di URL

`crates/app/src/lib.rs` membangun link `/pesanan/{order_number}?token={access_token}`.
Query URL dapat masuk ke browser history, access log, analytics, referer, dan
copy/paste. Ini bertentangan dengan tujuan menjaga private order access.

Mitigasi yang diperlukan: gunakan one-time exchange ke HttpOnly cookie atau
form POST untuk menukar token, redaksi query token dari logging, dan jangan
menampilkan token mentah setelah checkout.

Status: OPEN — critical/high blocker.

## Temuan medium

- `APP_BASE_URL` dipakai untuk Origin check; deployment wajib mengaturnya
  secara eksplisit dan harus diuji dengan reverse proxy.
- Rate limiter masih in-memory per process; deployment multi-instance perlu
  limiter terdistribusi.
- CSRF UI form belum mengirim header token; perlindungan saat ini bergantung
  pada same-origin `Origin`, sehingga perlu E2E regression test.
- Link WhatsApp, nama toko, dan instruksi bank masih memiliki fallback
  hardcoded di Leptos; data CMS belum sepenuhnya menjadi sumber runtime.
- URL gambar banner/product dari input harus tetap dibatasi allowlist/HTTPS
  dan diuji terhadap SSRF atau redirect tidak diinginkan.

## Kontrol yang teridentifikasi

- Query database menggunakan parameter SQLx.
- Password memakai Argon2id.
- Token sesi disimpan sebagai hash di database.
- Cookie sesi HttpOnly dan Secure pada production.
- Upload lokal memeriksa tipe, magic bytes, ukuran, dan path traversal.
- Mutasi admin melewati session/RBAC/CSRF middleware.

Status keseluruhan: NOT READY FOR RELEASE sampai SEC-001 ditutup dan runtime
security tests berhasil dijalankan.
