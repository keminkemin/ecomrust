# Known issues setelah QA Task 11

1. QA runtime belum dapat dijalankan karena Rust toolchain tidak tersedia.
2. Playwright belum terpasang dan belum memiliki lockfile/dependency install.
3. Database integration test belum dieksekusi pada PostgreSQL.
4. Token akses order masih dikirim melalui query URL (SEC-001, high).
5. Halaman publik CMS belum sepenuhnya membaca content/settings dari database;
   beberapa teks, kontak, WhatsApp, dan instruksi bank masih fallback statis.
6. Dashboard order metrics masih menampilkan placeholder, bukan agregasi live.
7. Rate limiting in-memory tidak cukup untuk deployment multi-instance.

Release gate: blocked sampai issue 4 ditutup dan seluruh test runtime utama
berhasil dieksekusi.
