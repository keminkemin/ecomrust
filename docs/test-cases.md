# Test cases Task 11

| ID | Area | Skenario | Expected |
|---|---|---|---|
| U-01 | Domain | Money subtotal, overflow, nonnegative | Nilai valid dan invalid ditangani eksplisit |
| U-02 | Domain | Cart duplicate, quantity, subtotal | Item digabung dan total benar |
| U-03 | Domain | Order state transitions | Hanya transisi yang diizinkan |
| U-04 | Domain | WhatsApp, content, banner validation | Input berbahaya/invalid ditolak |
| I-01 | Database | Fresh migration and seed | Semua migration/seed berhasil |
| I-02 | Repository | Product/category CRUD and duplicate SKU | Constraint dan CRUD benar |
| I-03 | Repository | Concurrent stock adjustment/checkout | Tidak ada stok negatif atau oversell |
| I-04 | Checkout | Duplicate idempotency and rollback | Satu order dan rollback atomik |
| I-05 | Auth | Login, expiry, logout, role, CSRF | Akses sesuai izin |
| I-06 | Orders | Payment, processing, shipping, completion, cancel | History/audit/stok konsisten |
| E-01 | E2E | Homepage/navigation/search/category/detail | Konten dan navigasi berfungsi |
| E-02 | E2E | Cart/checkout/manual payment | Checkout customer berhasil |
| E-03 | E2E | Admin CRUD/inventory/order workflow | Mutasi admin terproteksi |
| E-04 | E2E | Mobile viewport/accessibility smoke | Menu dan layout usable |
| S-01 | Security | XSS, SQLi, upload, PII/token leakage | Payload ditolak dan data privat aman |
| P-01 | Performance | Catalog SSR/read-only baseline | Measurement dicatat tanpa asumsi target |
