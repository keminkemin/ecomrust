# Laporan performa

Tidak ada benchmark yang dapat dijalankan pada Task 11.

Alasan:

- Cargo/server tidak tersedia.
- PostgreSQL tidak dijalankan.
- Tidak ada load-test tool atau baseline server aktif.

Measurement yang harus dikumpulkan pada environment berikutnya:

- p50/p95/p99 SSR `/`, `/products`, dan `/health`.
- Throughput dan error rate catalog read-only.
- Checkout concurrency pada fixture terisolasi.
- Pool usage/wait time PostgreSQL.
- Slow query log dan `EXPLAIN (ANALYZE, BUFFERS)` untuk pencarian/catalog.
- Ukuran release WASM dan asset CSS gzip/brotli.

Tidak ada target atau hasil numerik yang diinventasikan.
