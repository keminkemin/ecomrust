# Autentikasi administrator

Task 07 menambahkan sesi admin server-side berbasis PostgreSQL. Cookie
`admin_session` hanya menyimpan token mentah di browser dan database hanya
menyimpan SHA-256 token tersebut. Cookie sesi bersifat HttpOnly, SameSite=Lax,
dan Secure pada `APP_ENV=production`. Cookie `admin_csrf` tidak HttpOnly agar
klien dapat menggunakannya untuk header CSRF pada mutasi berikutnya.

Login membuat sesi baru selama delapan jam dan query sesi selalu menolak sesi
kedaluwarsa. `SUPER_ADMIN` ditulis sebagai `super_admin` di database dan dapat
mengelola pengguna; `ADMIN` hanya dapat mengakses dashboard. Login dibatasi lima
percobaan per IP per menit oleh limiter proses. Peristiwa login, logout, dan
penolakan akses disimpan di `security_audit_logs` tanpa password atau token.

Siapkan akun bootstrap tanpa menaruh password di source code:

```text
ADMIN_NAME="Pengelola Toko" ADMIN_EMAIL="admin@example.com" ADMIN_PASSWORD="password-ku-yang-panjang" ADMIN_ROLE=super_admin cargo run -p server --bin admin-bootstrap
```

Migrasi `0004_admin_auth.sql` harus dijalankan sebelum bootstrap. Endpoint
logout memeriksa Origin same-origin dan menghapus sesi di database.
