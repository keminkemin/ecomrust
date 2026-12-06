# Administrasi katalog dan inventory

Migrasi `0005_admin_catalog.sql` menambahkan relasi audit pada pergerakan stok
dan metadata upload. Produk dan kategori dinonaktifkan dengan flag `is_active`;
data tidak dihapus sehingga referensi order dan snapshot historis tetap aman.

Penyesuaian stok selalu membuka transaksi, mengunci varian dengan
`SELECT ... FOR UPDATE`, menolak hasil negatif/overflow, mengubah stok, lalu
mencatat `inventory_movements` dengan administrator pelaku. SKU dan slug
ditentukan unik oleh database dan semua input juga divalidasi pada application
service.

`infrastructure::storage::LocalImageStorage` hanya menerima JPEG/PNG/WebP
dengan magic bytes yang cocok dan batas 5 MiB. Nama file dibuat oleh server
dengan UUID; path pengguna tidak pernah dipakai langsung. Adapter object
storage dapat menggantikan abstraction ini pada deployment produksi.

Route admin yang tersedia mencakup `/admin/products`,
`/admin/products/new`, `/admin/products/{id}/edit`, `/admin/categories`, dan
`/admin/inventory`. Semua mutasi melewati session guard, RBAC, pemeriksaan
CSRF same-origin/token, dan audit event.
