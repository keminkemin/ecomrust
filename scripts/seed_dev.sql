BEGIN;

INSERT INTO categories (name, slug, description)
VALUES
    ('Elektronik', 'elektronik', 'Perangkat elektronik untuk kebutuhan sehari-hari.'),
    ('Fashion', 'fashion', 'Pakaian dan aksesori pilihan.'),
    ('Rumah Tangga', 'rumah-tangga', 'Perlengkapan rumah yang praktis.'),
    ('Kecantikan', 'kecantikan', 'Produk perawatan diri.'),
    ('Olahraga', 'olahraga', 'Perlengkapan untuk hidup aktif.')
ON CONFLICT (slug) DO UPDATE SET name = EXCLUDED.name, description = EXCLUDED.description, updated_at = now();

INSERT INTO products (category_id, name, slug, sku, description, base_price)
SELECT c.id, v.name, v.slug, v.sku, v.description, v.price
FROM (VALUES
    ('Elektronik', 'Headphone Nirkabel Harmoni', 'headphone-nirkabel-harmoni', 'EL-001', 'Audio jernih dengan baterai tahan lama.', 349000::bigint),
    ('Elektronik', 'Keyboard Mekanis Nusantara', 'keyboard-mekanis-nusantara', 'EL-002', 'Keyboard ringkas untuk kerja dan bermain.', 579000::bigint),
    ('Elektronik', 'Lampu Meja Pintar', 'lampu-meja-pintar', 'EL-003', 'Lampu meja dengan pengaturan kecerahan.', 219000::bigint),
    ('Elektronik', 'Power Bank 10000mAh', 'power-bank-10000mah', 'EL-004', 'Pengisian daya praktis saat bepergian.', 199000::bigint),
    ('Fashion', 'Kemeja Linen Senja', 'kemeja-linen-senja', 'FA-001', 'Kemeja linen ringan untuk cuaca tropis.', 289000::bigint),
    ('Fashion', 'Tas Kanvas Harian', 'tas-kanvas-harian', 'FA-002', 'Tas serbaguna dengan bahan kanvas kuat.', 159000::bigint),
    ('Fashion', 'Sneakers Langkah', 'sneakers-langkah', 'FA-003', 'Sneakers nyaman untuk aktivitas harian.', 449000::bigint),
    ('Fashion', 'Topi Rimba', 'topi-rimba', 'FA-004', 'Topi kasual dengan perlindungan matahari.', 99000::bigint),
    ('Rumah Tangga', 'Tumbler Stainless 500ml', 'tumbler-stainless-500ml', 'RT-001', 'Menjaga minuman tetap segar lebih lama.', 179000::bigint),
    ('Rumah Tangga', 'Kotak Penyimpanan Serbaguna', 'kotak-penyimpanan-serbaguna', 'RT-002', 'Organisasi rumah yang rapi dan mudah.', 89000::bigint),
    ('Rumah Tangga', 'Sprei Katun Nyaman', 'sprei-katun-nyaman', 'RT-003', 'Sprei lembut untuk tidur berkualitas.', 259000::bigint),
    ('Rumah Tangga', 'Set Alat Makan Kayu', 'set-alat-makan-kayu', 'RT-004', 'Set alat makan dengan sentuhan alami.', 129000::bigint),
    ('Kecantikan', 'Sunscreen Tropis SPF 50', 'sunscreen-tropis-spf-50', 'KC-001', 'Perlindungan ringan untuk aktivitas luar.', 149000::bigint),
    ('Kecantikan', 'Sabun Wajah Lembut', 'sabun-wajah-lembut', 'KC-002', 'Pembersih wajah untuk kulit sensitif.', 79000::bigint),
    ('Kecantikan', 'Body Lotion Bunga Pagi', 'body-lotion-bunga-pagi', 'KC-003', 'Pelembap dengan aroma bunga yang lembut.', 119000::bigint),
    ('Kecantikan', 'Lip Balm Alami', 'lip-balm-alami', 'KC-004', 'Perawatan bibir dengan bahan pilihan.', 59000::bigint),
    ('Olahraga', 'Matras Yoga Seimbang', 'matras-yoga-seimbang', 'OR-001', 'Matras nyaman untuk latihan di rumah.', 299000::bigint),
    ('Olahraga', 'Botol Olahraga 750ml', 'botol-olahraga-750ml', 'OR-002', 'Botol ringan untuk menemani latihan.', 139000::bigint),
    ('Olahraga', 'Resistance Band Set', 'resistance-band-set', 'OR-003', 'Set latihan kekuatan dengan lima tingkat.', 189000::bigint),
    ('Olahraga', 'Handuk Olahraga Cepat Kering', 'handuk-olahraga-cepat-kering', 'OR-004', 'Handuk ringkas dengan bahan cepat kering.', 109000::bigint)
) AS v(category_name, name, slug, sku, description, price)
JOIN categories c ON c.name = v.category_name
ON CONFLICT (slug) DO UPDATE SET name = EXCLUDED.name, description = EXCLUDED.description, base_price = EXCLUDED.base_price, updated_at = now();

INSERT INTO product_variants (product_id, sku, name, attributes, stock_quantity)
SELECT p.id, p.sku || '-STD', 'Standar', jsonb_build_object('warna', 'Serbaguna'), 25
FROM products p
WHERE p.sku IN ('EL-001','EL-002','EL-003','EL-004','FA-001','FA-002','FA-003','FA-004','RT-001','RT-002','RT-003','RT-004','KC-001','KC-002','KC-003','KC-004','OR-001','OR-002','OR-003','OR-004')
ON CONFLICT (sku) DO UPDATE SET stock_quantity = EXCLUDED.stock_quantity, is_active = TRUE;

INSERT INTO product_images (product_id, image_url, alt_text, sort_order)
SELECT p.id, 'https://placehold.co/800x800/png?text=' || p.sku, 'Gambar produk ' || p.name, 0
FROM products p
WHERE p.sku LIKE ANY (ARRAY['EL-%','FA-%','RT-%','KC-%','OR-%'])
  AND NOT EXISTS (SELECT 1 FROM product_images i WHERE i.product_id = p.id);

INSERT INTO inventory_movements (variant_id, quantity_change, reason)
SELECT v.id, 25, 'initial_stock'
FROM product_variants v
WHERE v.sku LIKE ANY (ARRAY['EL-%-STD','FA-%-STD','RT-%-STD','KC-%-STD','OR-%-STD'])
  AND NOT EXISTS (SELECT 1 FROM inventory_movements m WHERE m.variant_id = v.id AND m.reason = 'initial_stock');

INSERT INTO store_settings (key, value)
VALUES
    ('store_name', '"Toko Online Rust"'::jsonb),
    ('currency', '"IDR"'::jsonb),
    ('support_email', '"bantuan@example.test"'::jsonb),
    ('shipping_fee_idr', '15000'::jsonb),
    ('bank_name', '"BCA"'::jsonb),
    ('bank_account_number', '"1234567890"'::jsonb),
    ('bank_account_name', '"Toko Online Rust"'::jsonb),
    ('shipping_policy', '"Pengiriman tersedia ke seluruh Indonesia."'::jsonb)
ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = now();

INSERT INTO banners (title, subtitle, image_url, link_url, sort_order)
VALUES
    ('Belanja Nyaman Setiap Hari', 'Produk pilihan untuk kebutuhan Anda.', 'https://placehold.co/1200x500/png?text=Belanja+Nyaman', '/', 1),
    ('Koleksi Baru Telah Hadir', 'Temukan produk favorit Anda hari ini.', 'https://placehold.co/1200x500/png?text=Koleksi+Baru', '/', 2)
ON CONFLICT (title) DO UPDATE SET subtitle = EXCLUDED.subtitle, image_url = EXCLUDED.image_url, link_url = EXCLUDED.link_url, sort_order = EXCLUDED.sort_order, updated_at = now();

INSERT INTO content_pages (slug, title, body, is_published)
VALUES ('tentang-kami', 'Tentang Kami', 'Kami menghadirkan pengalaman belanja online yang aman dan nyaman.', TRUE)
ON CONFLICT (slug) DO UPDATE SET title = EXCLUDED.title, body = EXCLUDED.body, is_published = EXCLUDED.is_published, updated_at = now();

COMMIT;
