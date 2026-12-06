# Administrasi pesanan

Migrasi `0007_admin_orders.sql` menambahkan data kurir, nomor resi, catatan
admin, indeks pencarian pesanan, dan status `paid`.

`AdminOrderStatus` adalah state machine domain. Transisi yang diizinkan:

```text
PENDING_PAYMENT -> PAID -> PROCESSING -> SHIPPED -> COMPLETED
       |              |          |
       +--------------+----------+--> CANCELLED
```

Setiap transisi mengambil row order dengan `FOR UPDATE`, memeriksa status
terkini, menulis `order_status_history`, dan membuat audit event. Transisi ke
status yang sama bersifat idempotent. Pembatalan mengecek movement `release`
berdasarkan `reference_id` sebelum mengembalikan stok, sehingga stok tidak
pernah dilepas dua kali pada retry atau request bersamaan.

Endpoint perubahan status dan tracking hanya dapat dipanggil melalui session
admin yang valid, guard RBAC, dan perlindungan CSRF yang sudah dipakai route
admin lainnya.
