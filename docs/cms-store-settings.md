# CMS dan pengaturan toko

Task 10 menambahkan migrasi `0008_cms_featured.sql`, port application CMS,
repository SQLx, route admin, dan halaman publik berbahasa Indonesia.

Konten halaman disimpan sebagai teks biasa dan dirender dengan node teks Leptos;
HTML mentah tidak diterima. Validasi menolak `<script>` dan skema URL
`javascript:`. Banner hanya menerima URL HTTP(S), sedangkan unggahan gambar
tetap memakai storage tervalidasi dari Task 08.

Nomor WhatsApp dinormalisasi dari format Indonesia `08...` ke kode negara `62`
dan link publik menggunakan format resmi `https://wa.me/<nomor>`. Data privat
pesanan tidak dimasukkan ke URL kontak.

Pengaturan store, banner, konten, dan featured product dicatat melalui audit
event administrator. Semua mutasi melewati session/RBAC/CSRF guard.
