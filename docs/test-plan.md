# Rencana QA Task 11

## Ruang lingkup

QA mencakup domain/application unit test, migrasi dan repository PostgreSQL,
alur checkout dan admin, Playwright desktop/mobile, audit keamanan, serta
baseline performa katalog dan endpoint read-only.

## Prasyarat

- Rust stable, Cargo, SQLx/PostgreSQL.
- Node.js dependencies terpasang dari `package.json`.
- PostgreSQL development database dengan migrasi dan seed.
- Server berjalan pada `BASE_URL` yang digunakan Playwright.

## Gate

1. Format dan Clippy tanpa warning.
2. Unit dan integration test lulus.
3. SSR/WASM build lulus.
4. E2E desktop/mobile lulus.
5. Tidak ada critical/high finding terbuka.
6. Pengukuran performa dicatat dengan command, data, dan environment.

Environment saat eksekusi Task 11 tidak memenuhi prasyarat toolchain, sehingga
gate yang belum dapat dijalankan dicatat sebagai `BLOCKED`.
