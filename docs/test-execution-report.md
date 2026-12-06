# Laporan eksekusi QA

Tanggal: 2026-12-06

## Environment

- OS/shell: Windows PowerShell.
- `node` tersedia.
- `cargo`, `rustc`, dan `rustfmt` tidak tersedia pada PATH.
- `node_modules` tidak tersedia.
- `npm.cmd` tersedia, tetapi Playwright binary tidak terpasang.
- `docker.exe` tersedia; `docker compose config` berhasil membaca Compose,
  tetapi PostgreSQL/server tidak dijalankan pada eksekusi ini.

## Commands dan hasil aktual

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | BLOCKED: `cargo` tidak ditemukan |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | BLOCKED: `cargo` tidak ditemukan |
| `cargo test --workspace --all-features` | BLOCKED: `cargo` tidak ditemukan |
| `cargo build --workspace` | BLOCKED: `cargo` tidak ditemukan |
| `cargo audit` | BLOCKED: `cargo` tidak ditemukan |
| `npm.cmd run e2e -- --list` | BLOCKED: Playwright binary tidak terpasang |
| `npm.cmd audit --audit-level=high` | BLOCKED: lockfile npm tidak tersedia |
| `docker compose config` | PASS: konfigurasi PostgreSQL valid |

Tidak ada unit, integration, E2E, build, load-test, atau vulnerability scan
yang dapat dinyatakan PASS karena blocker tersebut. Tidak ada hasil test yang
difabrikasi.
