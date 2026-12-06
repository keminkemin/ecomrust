# Task 01.1 — Verifikasi Lengkap

Tanggal: 2026-12-06 (Asia/Jakarta)

| Pemeriksaan | Status | Catatan |
|---|---|---|
| PostgreSQL health | PASS | Container existing berstatus `healthy` |
| `pg_isready` | PASS | Menerima koneksi |
| `SELECT 1` | PASS | Mengembalikan `1` |
| Port binding efektif | FAIL | Container existing memiliki `5432/tcp: []` |
| Networking dev → PostgreSQL | FAIL | Hostname `postgres` tidak ter-resolve; container lama tidak punya network |
| Rust compiler | PASS | `rustc 1.100.1` dari image resmi Rust |
| Cargo fmt | PASS | Check berhasil |
| Cargo check | PASS | `cargo check --workspace` berhasil |
| Cargo clippy | PASS | Warnings denied berhasil |
| Cargo test | FAIL | Unit test lulus; SQLx integration tests gagal DNS ke test database |
| Leptos SSR build | PASS | `cargo build -p server --features ssr` berhasil |
| Leptos hydration build | PASS | WASM target berhasil |
| `cargo leptos build` | FAIL | Setelah konfigurasi diperbaiki, concurrent compile mengalami `SIGBUS` |
| Homepage runtime | NOT RUN | Tidak ada koneksi database dari dev container |
| `/health` runtime | NOT RUN | Tidak ada koneksi database dari dev container |

## Perubahan

- Ditambahkan `Dockerfile.dev` dengan toolchain Rust, WASM, cargo-leptos,
  Tailwind/Node, dan PostgreSQL client.
- Ditambahkan service `rust-dev` dan cache Cargo tanpa menghapus service atau
  volume PostgreSQL.
- Diperbaiki target cargo-leptos, fitur Leptos Router, UUID WASM, serta error
  kompilasi yang ditemukan oleh toolchain aktual.
- Cargo membuat `Cargo.lock` saat verifikasi karena sebelumnya file tersebut
  belum ada.

## Outstanding issues

Container PostgreSQL yang sedang berjalan sehat secara internal, tetapi adalah
container lama tanpa network Compose dan tanpa host port binding. Karena task
melarang recreate/delete volume, container itu tidak disentuh. Runtime dan
SQLx integration tests perlu diulang setelah PostgreSQL dijalankan sebagai
service Compose yang terhubung ke network yang sama tanpa menghapus volume.

`cargo leptos build` perlu diulang setelah isu resource/network selesai.

## Ready for Task 02

**NO** — kompilasi source siap, tetapi verifikasi runtime, networking, dan
integration tests belum lengkap.
