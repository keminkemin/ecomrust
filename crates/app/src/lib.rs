//! Storefront Leptos UI, SSR data loading, and hydration entry point.

use application::{
    CartIssueKind, CartQuote, CategoryView, PrivateOrderReceipt, ProductDetail, ProductPage,
    ProductQuery, ProductSort, ProductSummary,
};
use domain::{Cart, CheckoutRequest, CheckoutResult, ShippingAddress};
use leptos::prelude::*;
use leptos_router::{
    components::{A, Route, Router, Routes},
    hooks::{use_params_map, use_query_map},
    params::ParamsMap,
    path,
};
#[cfg(feature = "ssr")]
use sha2::{Digest, Sha256};

#[server(ListProducts, "/api")]
pub async fn list_products(query: ProductQuery) -> Result<ProductPage, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let repository = catalog_repository()?;
        application::ListProducts::new(repository)
            .execute(query)
            .await
            .map_err(|error| ServerFnError::ServerError(error.to_string()))
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetProduct, "/api")]
pub async fn get_product(slug: String) -> Result<Option<ProductDetail>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let repository = catalog_repository()?;
        application::GetProductBySlug::new(repository)
            .execute(slug)
            .await
            .map_err(|error| ServerFnError::ServerError(error.to_string()))
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = slug;
        unreachable!()
    }
}

#[server(QuoteCart, "/api")]
pub async fn quote_cart(cart: Cart) -> Result<CartQuote, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let repository = catalog_repository()?;
        application::QuoteCart::new(repository)
            .execute(cart)
            .await
            .map_err(ServerFnError::ServerError)
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = cart;
        unreachable!()
    }
}

#[server(CreateOrder, "/api")]
pub async fn create_order(request: CheckoutRequest) -> Result<CheckoutResult, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let repository = catalog_repository()?;
        application::CreateOrder::new(repository)
            .execute(request)
            .await
            .map_err(|error| ServerFnError::ServerError(error.to_string()))
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = request;
        unreachable!()
    }
}

#[server(GetPrivateOrder, "/api")]
pub async fn get_private_order(
    order_number: String,
    access_token: String,
) -> Result<Option<PrivateOrderReceipt>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let token_hash = format!("{:x}", Sha256::digest(access_token.as_bytes()));
        let repository = catalog_repository()?;
        application::GetPrivateOrder::new(repository)
            .execute(&order_number, &token_hash)
            .await
            .map_err(|error| ServerFnError::ServerError(error.to_string()))
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (order_number, access_token);
        unreachable!()
    }
}

#[derive(Clone, Copy)]
struct CartState {
    cart: RwSignal<Cart>,
    #[allow(dead_code)]
    restored: RwSignal<bool>,
}

impl Default for CartState {
    fn default() -> Self {
        Self {
            cart: RwSignal::new(Cart::default()),
            restored: RwSignal::new(false),
        }
    }
}

#[server(ListCategories, "/api")]
pub async fn list_categories() -> Result<Vec<CategoryView>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let repository = catalog_repository()?;
        application::ListCategories::new(repository)
            .execute()
            .await
            .map_err(|error| ServerFnError::ServerError(error.to_string()))
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[cfg(feature = "ssr")]
fn catalog_repository() -> Result<infrastructure::repositories::ProductRepository, ServerFnError> {
    dotenvy::dotenv().ok();
    let database_url = match std::env::var("DATABASE_URL") {
        Ok(value) => value,
        Err(_) => {
            return Err(ServerFnError::ServerError(
                "DATABASE_URL belum dikonfigurasi".to_owned(),
            ));
        }
    };
    let pool = match infrastructure::connect_pool(&database_url) {
        Ok(pool) => pool,
        Err(error) => return Err(ServerFnError::ServerError(error.to_string())),
    };
    Ok(infrastructure::repositories::ProductRepository::new(pool))
}

#[component]
pub fn App() -> impl IntoView {
    let cart_state = CartState::default();
    provide_context(cart_state);
    #[cfg(feature = "hydrate")]
    restore_cart(cart_state);
    view! {
        <html lang="id">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <meta name="description" content="Toko Online Rust - belanja mudah dan nyaman."/>
                <title>"Toko Online - Rust E-Commerce"</title>
                <link rel="stylesheet" href="/pkg/rust-ecommerce.css"/>
            </head>
            <body class="bg-slate-50 text-slate-900 antialiased">
                <Router>
                    <SiteHeader/>
                    <Routes fallback=|| view! { <NotFound/> }>
                        <Route path=path!("") view=HomePage/>
                        <Route path=path!("products/:slug") view=ProductDetailPage/>
                        <Route path=path!("products") view=CatalogPage/>
                        <Route path=path!("categories/:slug") view=CategoryPage/>
                        <Route path=path!("tentang-kami") view=AboutPage/>
                        <Route path=path!("about") view=AboutPage/>
                        <Route path=path!("contact") view=ContactPage/>
                        <Route path=path!("faq") view=FaqPage/>
                        <Route path=path!("terms") view=TermsPage/>
                        <Route path=path!("privacy") view=PrivacyPage/>
                        <Route path=path!("keranjang") view=CartPage/>
                        <Route path=path!("checkout") view=CheckoutPage/>
                        <Route path=path!("pesanan/:order_number") view=PrivateOrderPage/>
                        <Route path=path!("admin/login") view=AdminLoginPage/>
                        <Route path=path!("admin") view=AdminDashboardPage/>
                        <Route path=path!("admin/settings/users") view=AdminUsersPage/>
                        <Route path=path!("admin/products") view=AdminProductsPage/>
                        <Route path=path!("admin/products/new") view=AdminNewProductPage/>
                        <Route path=path!("admin/products/:id/edit") view=AdminEditProductPage/>
                        <Route path=path!("admin/categories") view=AdminCategoriesPage/>
                        <Route path=path!("admin/inventory") view=AdminInventoryPage/>
                        <Route path=path!("admin/orders") view=AdminOrdersPage/>
                        <Route path=path!("admin/orders/:id") view=AdminOrderDetailPage/>
                        <Route path=path!("admin/content") view=AdminContentPage/>
                        <Route path=path!("admin/banners") view=AdminBannersPage/>
                        <Route path=path!("admin/settings") view=AdminSettingsPage/>
                    </Routes>
                    <SiteFooter/>
                </Router>
            </body>
        </html>
    }
}

#[component]
fn AdminLoginPage() -> impl IntoView {
    view! { <main class="mx-auto max-w-md px-4 py-16"><h1 class="text-3xl font-bold">"Masuk Admin"</h1><p class="mt-2 text-slate-600">"Gunakan akun administrator toko."</p><form class="mt-8 space-y-4" method="post" action="/admin/login"><label class="block"><span class="mb-1 block text-sm font-medium">"Email"</span><input name="email" type="email" required autocomplete="username" class="w-full rounded-xl border border-slate-300 px-3 py-2.5"/></label><label class="block"><span class="mb-1 block text-sm font-medium">"Kata sandi"</span><input name="password" type="password" required autocomplete="current-password" class="w-full rounded-xl border border-slate-300 px-3 py-2.5"/></label><button class="w-full rounded-xl bg-slate-900 px-4 py-3 font-semibold text-white" type="submit">"Masuk"</button></form></main> }
}

#[component]
fn AdminDashboardPage() -> impl IntoView {
    view! { <main class="mx-auto max-w-6xl px-4 py-12"><h1 class="text-3xl font-bold">"Dasbor Admin"</h1><p class="mt-2 text-slate-600">"Selamat datang di pengelolaan toko."</p><form class="mt-6" method="post" action="/admin/logout"><button class="rounded-xl border border-slate-300 px-4 py-2" type="submit">"Keluar"</button></form></main> }
}

#[component]
fn AdminUsersPage() -> impl IntoView {
    view! { <main class="mx-auto max-w-6xl px-4 py-12"><h1 class="text-3xl font-bold">"Pengguna Admin"</h1><p class="mt-2 text-slate-600">"Halaman ini hanya dapat diakses SUPER_ADMIN."</p></main> }
}

#[component]
fn AdminProductsPage() -> impl IntoView {
    view! { <main class="mx-auto max-w-6xl px-4 py-12"><div class="flex items-center justify-between"><h1 class="text-3xl font-bold">"Produk"</h1><A href="/admin/products/new" attr:class="rounded-xl bg-slate-900 px-4 py-2 text-sm font-semibold text-white">"Tambah produk"</A></div><p class="mt-3 text-slate-600">"Kelola produk, SKU, harga, dan status katalog."</p></main> }
}

#[component]
fn AdminNewProductPage() -> impl IntoView {
    view! { <main class="mx-auto max-w-xl px-4 py-12"><h1 class="text-3xl font-bold">"Tambah produk"</h1><form method="post" action="/admin/products" class="mt-8 space-y-4"><input name="name" required placeholder="Nama produk" class="w-full rounded-xl border border-slate-300 px-3 py-2.5"/><input name="slug" required pattern="[a-z0-9-]+" placeholder="slug-produk" class="w-full rounded-xl border border-slate-300 px-3 py-2.5"/><input name="sku" required placeholder="SKU" class="w-full rounded-xl border border-slate-300 px-3 py-2.5"/><input name="base_price" required type="number" min="0" placeholder="Harga IDR" class="w-full rounded-xl border border-slate-300 px-3 py-2.5"/><textarea name="description" placeholder="Deskripsi" class="w-full rounded-xl border border-slate-300 px-3 py-2.5"></textarea><button type="submit" class="rounded-xl bg-slate-900 px-4 py-3 font-semibold text-white">"Simpan produk"</button></form></main> }
}

#[component]
fn AdminInventoryPage() -> impl IntoView {
    view! { <main class="mx-auto max-w-6xl px-4 py-12"><h1 class="text-3xl font-bold">"Inventori"</h1><p class="mt-3 text-slate-600">"Penyesuaian stok menggunakan transaksi dan penguncian baris."</p><form method="post" action="/admin/inventory/adjust" class="mt-8 grid max-w-xl gap-4"><input name="variant_id" required placeholder="ID varian" class="rounded-xl border border-slate-300 px-3 py-2.5"/><input name="quantity_change" required type="number" placeholder="Perubahan stok" class="rounded-xl border border-slate-300 px-3 py-2.5"/><input name="reason" required minlength="3" placeholder="Alasan" class="rounded-xl border border-slate-300 px-3 py-2.5"/><button type="submit" class="rounded-xl bg-slate-900 px-4 py-3 font-semibold text-white">"Simpan penyesuaian"</button></form></main> }
}

#[component]
fn AdminEditProductPage() -> impl IntoView {
    view! { <main class="mx-auto max-w-xl px-4 py-12"><h1 class="text-3xl font-bold">"Edit produk"</h1><p class="mt-3 text-slate-600">"Gunakan formulir produk untuk memperbarui informasi katalog."</p></main> }
}

#[component]
fn AdminCategoriesPage() -> impl IntoView {
    view! { <main class="mx-auto max-w-6xl px-4 py-12"><h1 class="text-3xl font-bold">"Kategori"</h1><p class="mt-3 text-slate-600">"Kategori dapat dinonaktifkan tanpa menghapus histori produk."</p><form method="post" action="/admin/categories" class="mt-8 grid max-w-xl gap-4"><input name="name" required placeholder="Nama kategori" class="rounded-xl border border-slate-300 px-3 py-2.5"/><input name="slug" required pattern="[a-z0-9-]+" placeholder="slug-kategori" class="rounded-xl border border-slate-300 px-3 py-2.5"/><textarea name="description" placeholder="Deskripsi" class="rounded-xl border border-slate-300 px-3 py-2.5"></textarea><button type="submit" class="rounded-xl bg-slate-900 px-4 py-3 font-semibold text-white">"Simpan kategori"</button></form></main> }
}

#[component]
fn AdminOrdersPage() -> impl IntoView {
    view! { <main class="mx-auto max-w-6xl px-4 py-12"><h1 class="text-3xl font-bold">"Pesanan"</h1><p class="mt-3 text-slate-600">"Pantau pembayaran, proses, pengiriman, dan penyelesaian pesanan."</p><section class="mt-8 grid gap-4 sm:grid-cols-3"><div class="rounded-2xl border border-slate-200 bg-white p-5"><p class="text-sm text-slate-500">"Total pesanan"</p><p class="mt-2 text-2xl font-bold">"â€”"</p></div><div class="rounded-2xl border border-slate-200 bg-white p-5"><p class="text-sm text-slate-500">"Menunggu pembayaran"</p><p class="mt-2 text-2xl font-bold">"â€”"</p></div><div class="rounded-2xl border border-slate-200 bg-white p-5"><p class="text-sm text-slate-500">"Pendapatan terkonfirmasi"</p><p class="mt-2 text-2xl font-bold">"â€”"</p></div></section><p class="mt-8 rounded-xl bg-amber-50 p-4 text-sm text-amber-900">"Gunakan detail pesanan untuk menjalankan transisi status yang tercatat."</p></main> }
}

#[component]
fn AdminOrderDetailPage() -> impl IntoView {
    view! { <main class="mx-auto max-w-3xl px-4 py-12"><h1 class="text-3xl font-bold">"Detail pesanan"</h1><p class="mt-3 text-slate-600">"Perubahan status memerlukan sesi administrator dan dicatat dalam histori."</p><form method="post" action="/admin/orders/transition" class="mt-8 grid gap-4"><input name="order_id" required placeholder="ID pesanan" class="rounded-xl border border-slate-300 px-3 py-2.5"/><select name="action" class="rounded-xl border border-slate-300 px-3 py-2.5"><option value="paid">"Konfirmasi pembayaran"</option><option value="processing">"Mulai diproses"</option><option value="shipped">"Tandai dikirim"</option><option value="completed">"Selesaikan"</option><option value="cancelled">"Batalkan"</option></select><textarea name="note" placeholder="Catatan admin" class="rounded-xl border border-slate-300 px-3 py-2.5"></textarea><button type="submit" class="rounded-xl bg-slate-900 px-4 py-3 font-semibold text-white">"Simpan status"</button></form><form method="post" action="/admin/orders/tracking" class="mt-8 grid gap-4"><input name="order_id" required placeholder="ID pesanan" class="rounded-xl border border-slate-300 px-3 py-2.5"/><input name="courier_name" required placeholder="Nama kurir" class="rounded-xl border border-slate-300 px-3 py-2.5"/><input name="tracking_number" required placeholder="Nomor resi" class="rounded-xl border border-slate-300 px-3 py-2.5"/><button type="submit" class="rounded-xl border border-slate-300 px-4 py-3 font-semibold">"Simpan pengiriman"</button></form></main> }
}

#[component]
fn ContactPage() -> impl IntoView {
    view! { <main class="mx-auto max-w-3xl px-4 py-16"><h1 class="text-4xl font-bold">"Kontak"</h1><p class="mt-5 text-slate-600">"Hubungi kami melalui WhatsApp atau email untuk bantuan."</p><a class="mt-6 inline-flex rounded-xl bg-green-600 px-4 py-3 font-semibold text-white" href="https://wa.me/6281234567890" target="_blank" rel="noreferrer">"Chat WhatsApp"</a></main> }
}
#[component]
fn FaqPage() -> impl IntoView {
    view! { <main class="mx-auto max-w-3xl px-4 py-16"><h1 class="text-4xl font-bold">"Pertanyaan Umum"</h1><details class="mt-8 rounded-xl border border-slate-200 bg-white p-4"><summary class="font-semibold">"Bagaimana pembayaran dilakukan?"</summary><p class="mt-3 text-slate-600">"Pembayaran dilakukan melalui transfer bank manual sesuai instruksi pesanan."</p></details></main> }
}
#[component]
fn TermsPage() -> impl IntoView {
    view! { <main class="mx-auto max-w-3xl px-4 py-16"><h1 class="text-4xl font-bold">"Syarat dan Ketentuan"</h1><p class="mt-5 whitespace-pre-line text-slate-600">"Gunakan toko dengan itikad baik. Detail pesanan dan pembayaran harus benar."</p></main> }
}
#[component]
fn PrivacyPage() -> impl IntoView {
    view! { <main class="mx-auto max-w-3xl px-4 py-16"><h1 class="text-4xl font-bold">"Kebijakan Privasi"</h1><p class="mt-5 text-slate-600">"Kami menggunakan data yang diperlukan untuk memproses pesanan dan memberikan dukungan."</p></main> }
}
#[component]
fn AdminContentPage() -> impl IntoView {
    view! { <main class="mx-auto max-w-3xl px-4 py-12"><h1 class="text-3xl font-bold">"Konten halaman"</h1><form method="post" action="/admin/content" class="mt-8 grid gap-4"><input name="slug" required placeholder="about" class="rounded-xl border border-slate-300 px-3 py-2.5"/><input name="title" required placeholder="Judul" class="rounded-xl border border-slate-300 px-3 py-2.5"/><textarea name="body" required rows="10" placeholder="Konten teks" class="rounded-xl border border-slate-300 px-3 py-2.5"></textarea><label><input type="checkbox" name="is_published"/> " Terbitkan"</label><button class="rounded-xl bg-slate-900 px-4 py-3 font-semibold text-white">"Simpan konten"</button></form></main> }
}
#[component]
fn AdminBannersPage() -> impl IntoView {
    view! { <main class="mx-auto max-w-3xl px-4 py-12"><h1 class="text-3xl font-bold">"Banner beranda"</h1><form method="post" action="/admin/banners" class="mt-8 grid gap-4"><input name="title" required placeholder="Judul banner" class="rounded-xl border border-slate-300 px-3 py-2.5"/><input name="image_url" required type="url" placeholder="https://..." class="rounded-xl border border-slate-300 px-3 py-2.5"/><input name="link_url" type="url" placeholder="Tautan (opsional)" class="rounded-xl border border-slate-300 px-3 py-2.5"/><input name="sort_order" type="number" min="0" value="0" class="rounded-xl border border-slate-300 px-3 py-2.5"/><label><input type="checkbox" name="is_active"/> " Aktif"</label><button class="rounded-xl bg-slate-900 px-4 py-3 font-semibold text-white">"Simpan banner"</button></form></main> }
}
#[component]
fn AdminSettingsPage() -> impl IntoView {
    view! { <main class="mx-auto max-w-3xl px-4 py-12"><h1 class="text-3xl font-bold">"Pengaturan toko"</h1><form method="post" action="/admin/settings" class="mt-8 grid gap-4"><input name="store_name" required placeholder="Nama toko" class="rounded-xl border border-slate-300 px-3 py-2.5"/><input name="email" required type="email" placeholder="Email" class="rounded-xl border border-slate-300 px-3 py-2.5"/><input name="phone" required placeholder="Telepon" class="rounded-xl border border-slate-300 px-3 py-2.5"/><input name="whatsapp" required placeholder="WhatsApp 0812..." class="rounded-xl border border-slate-300 px-3 py-2.5"/><input name="bank_name" required placeholder="Nama bank" class="rounded-xl border border-slate-300 px-3 py-2.5"/><input name="bank_account_number" required placeholder="Nomor rekening" class="rounded-xl border border-slate-300 px-3 py-2.5"/><input name="bank_account_name" required placeholder="Nama pemilik rekening" class="rounded-xl border border-slate-300 px-3 py-2.5"/><input name="shipping_fee_idr" required type="number" min="0" placeholder="Ongkos kirim IDR" class="rounded-xl border border-slate-300 px-3 py-2.5"/><input name="logo_url" type="url" placeholder="URL logo" class="rounded-xl border border-slate-300 px-3 py-2.5"/><button class="rounded-xl bg-slate-900 px-4 py-3 font-semibold text-white">"Simpan pengaturan"</button></form></main> }
}

#[cfg(feature = "hydrate")]
fn restore_cart(state: CartState) {
    Effect::new(move |_| {
        if state.restored.get() {
            return;
        }
        let Some(storage) =
            web_sys::window().and_then(|window| window.local_storage().ok().flatten())
        else {
            state.restored.set(true);
            return;
        };
        let cart = parse_stored_cart(
            storage
                .get_item("rust-ecommerce-cart-v1")
                .ok()
                .flatten()
                .as_deref(),
        );
        state.cart.set(cart);
        state.restored.set(true);
    });
    Effect::new(move |_| {
        let cart = state.cart.get();
        if !state.restored.get() {
            return;
        }
        if let Some(storage) =
            web_sys::window().and_then(|window| window.local_storage().ok().flatten())
        {
            if let Ok(serialized) = serde_json::to_string(&cart) {
                let _ = storage.set_item("rust-ecommerce-cart-v1", &serialized);
            }
        }
    });
}

#[cfg(any(feature = "hydrate", test))]
fn parse_stored_cart(value: Option<&str>) -> Cart {
    value
        .and_then(|value| serde_json::from_str::<Cart>(value).ok())
        .unwrap_or_default()
}

#[component]
fn SiteHeader() -> impl IntoView {
    let (mobile_open, set_mobile_open) = signal(false);
    let cart_state = use_context::<CartState>().unwrap_or_default();
    view! {
        <header class="sticky top-0 z-40 border-b border-slate-200 bg-white/95 backdrop-blur">
            <div class="mx-auto flex max-w-7xl items-center gap-3 px-4 py-3 sm:px-6 lg:px-8">
                <button type="button" class="rounded-lg p-2 text-slate-700 hover:bg-slate-100 focus:outline-none focus:ring-2 focus:ring-brand-500 lg:hidden" aria-label="Buka menu navigasi" aria-controls="mobile-navigation" aria-expanded=move || mobile_open.get() on:click=move |_| set_mobile_open.update(|open| *open = !*open)>
                    <span class="text-xl" aria-hidden="true">"â˜°"</span>
                </button>
                <A href="/" attr:class="flex shrink-0 items-center gap-2" attr:aria-label="Toko Online Rust, beranda">
                    <span class="grid h-10 w-10 place-items-center rounded-xl bg-brand-600 font-bold text-white">"R"</span>
                    <span class="hidden text-lg font-bold tracking-tight text-slate-950 sm:inline">"Toko Rust"</span>
                </A>
                <nav class="hidden items-center gap-6 text-sm font-medium lg:flex" aria-label="Navigasi utama">
                    <A href="/" attr:class="text-slate-700 hover:text-brand-700">"Beranda"</A>
                    <A href="/products" attr:class="text-slate-700 hover:text-brand-700">"Produk"</A>
                    <A href="/tentang-kami" attr:class="text-slate-700 hover:text-brand-700">"Tentang Kami"</A>
                </nav>
                <form class="ml-auto hidden max-w-sm flex-1 md:flex" action="/products" method="get" role="search">
                    <label class="sr-only" for="product-search">"Cari produk"</label>
                    <div class="relative w-full">
                        <input id="product-search" name="q" type="search" placeholder="Cari produk..." class="w-full rounded-xl border border-slate-200 bg-slate-50 px-4 py-2.5 pr-10 text-sm outline-none transition focus:border-brand-500 focus:ring-2 focus:ring-brand-100"/>
                        <span class="pointer-events-none absolute right-3 top-2.5 text-slate-400" aria-hidden="true">"âŒ•"</span>
                    </div>
                </form>
                <A href="/keranjang" attr:class="relative rounded-xl p-2.5 text-slate-700 hover:bg-slate-100 focus:outline-none focus:ring-2 focus:ring-brand-500" attr:aria-label="Keranjang belanja">
                    <span class="text-xl" aria-hidden="true">"ðŸ›’"</span>
                    <span class="absolute -right-1 -top-1 grid h-5 min-w-5 place-items-center rounded-full bg-brand-600 px-1 text-xs font-semibold text-white">{move || cart_state.cart.get().item_count()}</span>
                </A>
            </div>
            <div class="border-t border-slate-100 px-4 py-2 md:hidden">
                <form action="/products" method="get" role="search">
                    <label class="sr-only" for="mobile-product-search">"Cari produk"</label>
                    <input id="mobile-product-search" name="q" type="search" placeholder="Cari produk..." class="w-full rounded-xl border border-slate-200 bg-slate-50 px-4 py-2.5 text-sm outline-none focus:border-brand-500 focus:ring-2 focus:ring-brand-100"/>
                </form>
            </div>
            <nav id="mobile-navigation" class:hidden=move || !mobile_open.get() class="border-t border-slate-100 bg-white px-4 py-3 lg:hidden" aria-label="Navigasi mobile">
                <div class="flex flex-col gap-1 text-sm font-medium">
                    <A href="/" attr:class="rounded-lg px-3 py-2 hover:bg-slate-50">"Beranda"</A>
                    <A href="/products" attr:class="rounded-lg px-3 py-2 hover:bg-slate-50">"Produk"</A>
                    <A href="/tentang-kami" attr:class="rounded-lg px-3 py-2 hover:bg-slate-50">"Tentang Kami"</A>
                </div>
            </nav>
        </header>
    }
}

#[component]
fn HomePage() -> impl IntoView {
    let products = Resource::new(
        || (),
        |_| async {
            list_products(ProductQuery {
                page: 1,
                per_page: 8,
                ..ProductQuery::default()
            })
            .await
        },
    );
    view! {
        <main>
            <HeroBanner/>
            <Suspense fallback=|| view! { <section class="mx-auto max-w-7xl px-4 py-16 sm:px-6 lg:px-8"><LoadingSkeleton count=4/></section> }>
                {move || products.get().map(|result| match result {
                    Ok(page) if page.items.is_empty() => view! { <EmptyState title="Belum ada produk" description="Katalog sedang disiapkan. Silakan kembali lagi nanti."/> }.into_any(),
                    Ok(page) => view! { <CatalogSections products=page.items/> }.into_any(),
                    Err(_) => view! { <StorefrontError/> }.into_any(),
                })}
            </Suspense>
            <Advantages/>
            <ContactSection/>
        </main>
    }
}

#[component]
fn CatalogPage() -> impl IntoView {
    let query = use_query_map();
    let products = Resource::new(
        move || query.get(),
        |params| async move { list_products(product_query_from_params(&params)).await },
    );
    view! {
        <main class="mx-auto min-h-[60vh] max-w-7xl px-4 py-10 sm:px-6 lg:px-8">
            <Breadcrumb items=vec![("Beranda".to_owned(), "/".to_owned()), ("Produk".to_owned(), "/products".to_owned())]/>
            <div class="mt-8"><p class="text-sm font-semibold text-brand-700">"Koleksi kami"</p><h1 class="mt-1 text-3xl font-bold tracking-tight">"Semua Produk"</h1></div>
            <form action="/products" method="get" class="mt-6 grid gap-3 rounded-2xl border border-slate-200 bg-white p-4 sm:grid-cols-2 lg:grid-cols-6" aria-label="Filter produk">
                <label class="lg:col-span-2"><span class="mb-1 block text-sm font-medium">"Cari produk"</span><input name="q" type="search" value=move || query.get().get("q").unwrap_or_default() placeholder="Nama atau SKU" class="w-full rounded-xl border border-slate-300 px-3 py-2 text-sm"/></label>
                <label><span class="mb-1 block text-sm font-medium">"Kategori"</span><select name="category" class="w-full rounded-xl border border-slate-300 px-3 py-2 text-sm"><option value="">"Semua kategori"</option><option value="elektronik">"Elektronik"</option><option value="fashion">"Fashion"</option><option value="rumah-tangga">"Rumah Tangga"</option><option value="kecantikan">"Kecantikan"</option><option value="olahraga">"Olahraga"</option></select></label>
                <label><span class="mb-1 block text-sm font-medium">"Harga minimum"</span><input name="min_price" type="number" min="0" step="1" class="w-full rounded-xl border border-slate-300 px-3 py-2 text-sm"/></label>
                <label><span class="mb-1 block text-sm font-medium">"Harga maksimum"</span><input name="max_price" type="number" min="0" step="1" class="w-full rounded-xl border border-slate-300 px-3 py-2 text-sm"/></label>
                <label><span class="mb-1 block text-sm font-medium">"Urutkan"</span><select name="sort" class="w-full rounded-xl border border-slate-300 px-3 py-2 text-sm"><option value="newest">"Terbaru"</option><option value="price_asc">"Harga terendah"</option><option value="price_desc">"Harga tertinggi"</option></select></label>
                <label class="flex items-center gap-2 text-sm lg:col-span-2"><input name="available" value="1" type="checkbox" class="h-4 w-4 rounded border-slate-300 text-brand-600"/><span>"Tampilkan yang tersedia saja"</span></label>
                <button type="submit" class="rounded-xl bg-brand-600 px-4 py-2 text-sm font-semibold text-white hover:bg-brand-700">"Terapkan filter"</button>
            </form>
            <Suspense fallback=|| view! { <LoadingSkeleton count=8/> }>
                {move || products.get().map(|result| match result {
                    Ok(page) if page.items.is_empty() => view! { <EmptyState title="Belum ada produk" description="Produk pilihan kami akan segera hadir."/> }.into_any(),
                    Ok(page) => view! { <><div class="mt-8 grid grid-cols-2 gap-4 md:grid-cols-3 lg:grid-cols-4">{page.items.into_iter().map(|product| view! { <ProductCard product/> }).collect_view()}</div><Pagination current=page.page total=page.total_pages/></> }.into_any(),
                    Err(_) => view! { <StorefrontError/> }.into_any(),
                })}
            </Suspense>
        </main>
    }
}

#[component]
fn CatalogSections(products: Vec<ProductSummary>) -> impl IntoView {
    let featured = products.iter().take(4).cloned().collect::<Vec<_>>();
    let new_arrivals = products.iter().skip(4).take(4).cloned().collect::<Vec<_>>();
    view! {
        <section class="mx-auto max-w-7xl px-4 py-14 sm:px-6 lg:px-8" aria-labelledby="category-heading">
            <div class="flex items-end justify-between gap-4"><div><p class="text-sm font-semibold text-brand-700">"Jelajahi pilihan"</p><h2 id="category-heading" class="mt-1 text-2xl font-bold tracking-tight sm:text-3xl">"Belanja sesuai kebutuhan"</h2></div><A href="/products" attr:class="hidden text-sm font-semibold text-brand-700 hover:text-brand-900 sm:inline">"Lihat semua â†’"</A></div>
            <div class="mt-7 grid grid-cols-2 gap-3 sm:grid-cols-5"><CategoryCard name="Elektronik" slug="elektronik" icon="âŒ"/><CategoryCard name="Fashion" slug="fashion" icon="âœ¦"/><CategoryCard name="Rumah Tangga" slug="rumah-tangga" icon="âŒ‚"/><CategoryCard name="Kecantikan" slug="kecantikan" icon="âœ¿"/><CategoryCard name="Olahraga" slug="olahraga" icon="ï¼‹"/></div>
        </section>
        <section class="bg-white py-14" aria-labelledby="featured-heading">
            <div class="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8"><div class="flex items-end justify-between gap-4"><div><p class="text-sm font-semibold text-brand-700">"Pilihan untukmu"</p><h2 id="featured-heading" class="mt-1 text-2xl font-bold tracking-tight sm:text-3xl">"Produk unggulan"</h2></div><A href="/products" attr:class="text-sm font-semibold text-brand-700 hover:text-brand-900">"Lihat semua â†’"</A></div><div class="mt-7 grid grid-cols-2 gap-4 md:grid-cols-4">{featured.into_iter().map(|product| view! { <ProductCard product/> }).collect_view()}</div></div>
        </section>
        <section class="mx-auto max-w-7xl px-4 py-14 sm:px-6 lg:px-8" aria-labelledby="new-heading">
            <div class="rounded-3xl bg-brand-950 p-6 text-white sm:p-10"><div class="flex flex-col justify-between gap-6 md:flex-row md:items-center"><div><p class="text-sm font-semibold text-brand-300">"Baru datang"</p><h2 id="new-heading" class="mt-2 text-2xl font-bold sm:text-3xl">"Temukan produk terbaru"</h2><p class="mt-2 max-w-xl text-sm text-slate-300">"Pilihan baru dengan kualitas terbaik untuk menemani aktivitas sehari-hari."</p></div><A href="/products" attr:class="inline-flex shrink-0 items-center justify-center rounded-xl bg-white px-5 py-3 text-sm font-semibold text-brand-950 hover:bg-brand-50">"Jelajahi sekarang"</A></div></div>
            <div class="mt-8 grid grid-cols-2 gap-4 md:grid-cols-4">{new_arrivals.into_iter().map(|product| view! { <ProductCard product/> }).collect_view()}</div>
        </section>
    }
}

#[component]
fn HeroBanner() -> impl IntoView {
    view! { <section class="overflow-hidden bg-brand-950 text-white"><div class="mx-auto grid max-w-7xl items-center gap-8 px-4 py-16 sm:px-6 md:grid-cols-2 md:py-24 lg:px-8"><div><p class="text-sm font-semibold uppercase tracking-[0.18em] text-brand-300">"Belanja lebih berarti"</p><h1 class="mt-4 max-w-xl text-4xl font-bold tracking-tight sm:text-5xl lg:text-6xl">"Kebutuhanmu, pilihan terbaik kami."</h1><p class="mt-5 max-w-lg text-base leading-7 text-slate-300">"Temukan produk berkualitas untuk membuat hari-harimu lebih praktis dan menyenangkan."</p><div class="mt-8 flex flex-wrap gap-3"><A href="/products" attr:class="inline-flex items-center justify-center rounded-xl bg-brand-500 px-5 py-3 text-sm font-semibold text-white shadow-lg shadow-brand-950/30 hover:bg-brand-400">"Mulai belanja"</A><A href="/tentang-kami" attr:class="inline-flex items-center justify-center rounded-xl border border-slate-600 px-5 py-3 text-sm font-semibold text-white hover:bg-white/10">"Kenali kami"</A></div></div><div class="relative hidden md:block"><div class="aspect-square rounded-[2rem] bg-gradient-to-br from-brand-400 via-brand-700 to-slate-950 p-8 shadow-2xl"><div class="flex h-full items-end rounded-[1.5rem] border border-white/20 bg-white/10 p-6"><div><span class="text-7xl" aria-hidden="true">"âœ¦"</span><p class="mt-4 text-lg font-semibold">"Kualitas untuk keseharian"</p></div></div></div></div></div></section> }
}

#[component]
fn Advantages() -> impl IntoView {
    view! { <section class="border-y border-slate-200 bg-white" aria-label="Keunggulan toko"><div class="mx-auto grid max-w-7xl gap-6 px-4 py-10 sm:grid-cols-3 sm:px-6 lg:px-8"><Advantage icon="âœ“" title="Pilihan terpercaya" text="Produk dikurasi untuk kebutuhanmu."/><Advantage icon="â†º" title="Belanja tanpa khawatir" text="Dukungan kami siap membantu."/><Advantage icon="âŒ" title="Pengiriman aman" text="Pesanan dikemas dengan perhatian."/></div></section> }
}

#[component]
fn Advantage(icon: &'static str, title: &'static str, text: &'static str) -> impl IntoView {
    view! { <div class="flex gap-4"><span class="grid h-11 w-11 shrink-0 place-items-center rounded-xl bg-brand-50 text-xl text-brand-700" aria-hidden="true">{icon}</span><div><h3 class="font-semibold">{title}</h3><p class="mt-1 text-sm text-slate-600">{text}</p></div></div> }
}

#[component]
fn ContactSection() -> impl IntoView {
    view! { <section class="mx-auto max-w-7xl px-4 py-14 sm:px-6 lg:px-8"><div class="rounded-3xl border border-slate-200 bg-slate-100 px-6 py-10 text-center sm:px-12"><p class="text-sm font-semibold text-brand-700">"Butuh bantuan?"</p><h2 class="mt-2 text-2xl font-bold">"Kami siap membantu belanjamu"</h2><p class="mx-auto mt-3 max-w-xl text-sm leading-6 text-slate-600">"Hubungi kami untuk pertanyaan produk, pesanan, atau informasi lainnya."</p><a href="mailto:bantuan@example.test" class="mt-6 inline-flex items-center rounded-xl bg-brand-600 px-5 py-3 text-sm font-semibold text-white hover:bg-brand-700">"Hubungi kami"</a></div></section> }
}

#[component]
fn SiteFooter() -> impl IntoView {
    view! { <><a href="https://wa.me/6281234567890" target="_blank" rel="noreferrer" aria-label="Hubungi melalui WhatsApp" class="fixed bottom-5 right-5 z-40 rounded-full bg-green-600 px-5 py-3 font-semibold text-white shadow-lg">"WhatsApp"</a><footer class="border-t border-slate-200 bg-white"><div class="mx-auto flex max-w-7xl flex-col gap-5 px-4 py-8 text-sm text-slate-600 sm:flex-row sm:items-center sm:justify-between sm:px-6 lg:px-8"><div><p class="font-semibold text-slate-900">"Toko Rust"</p><p class="mt-1">"Belanja mudah untuk keseharian."</p></div><div class="flex gap-5"><A href="/tentang-kami" attr:class="hover:text-brand-700">"Tentang kami"</A><A href="/contact" attr:class="hover:text-brand-700">"Kontak"</A><a href="mailto:bantuan@example.test" class="hover:text-brand-700">"Bantuan"</a></div><p>"Â© Toko Rust"</p></div></footer></> }
}

#[component]
pub fn ProductCard(product: ProductSummary) -> impl IntoView {
    let image_url = product
        .image_url
        .clone()
        .unwrap_or_else(|| "https://placehold.co/800x800/png?text=Produk".to_owned());
    let category = product
        .category_name
        .clone()
        .unwrap_or_else(|| "Koleksi".to_owned());
    view! { <article class="group min-w-0"><A href=format!("/products/{}", product.slug) attr:class="block"><div class="aspect-square overflow-hidden rounded-2xl bg-slate-100"><img src=image_url alt=product.name.clone() loading="lazy" class="h-full w-full object-cover transition duration-300 group-hover:scale-105"/></div><div class="mt-3"><p class="text-xs font-medium text-slate-500">{category}</p><h3 class="mt-1 truncate text-sm font-semibold text-slate-900 group-hover:text-brand-700 sm:text-base">{product.name.clone()}</h3><p class="mt-1 text-sm font-bold text-brand-700">{format_idr(product.price_idr)}</p></div></A></article> }
}

#[component]
pub fn CategoryCard(name: &'static str, slug: &'static str, icon: &'static str) -> impl IntoView {
    view! { <A href=format!("/categories/{slug}") attr:class="group rounded-2xl border border-slate-200 bg-white p-4 text-center transition hover:-translate-y-0.5 hover:border-brand-200 hover:shadow-md"><span class="mx-auto grid h-12 w-12 place-items-center rounded-xl bg-brand-50 text-2xl text-brand-700" aria-hidden="true">{icon}</span><span class="mt-3 block text-xs font-semibold text-slate-700 sm:text-sm">{name}</span></A> }
}

#[component]
pub fn Button(label: &'static str, #[prop(optional)] kind: Option<&'static str>) -> impl IntoView {
    let class = match kind.unwrap_or("primary") {
        "secondary" => "border border-slate-300 bg-white text-slate-800 hover:bg-slate-50",
        _ => "bg-brand-600 text-white hover:bg-brand-700",
    };
    view! { <button type="button" class=format!("inline-flex items-center justify-center rounded-xl px-4 py-2.5 text-sm font-semibold focus:outline-none focus:ring-2 focus:ring-brand-500 focus:ring-offset-2 {class}")>{label}</button> }
}

#[component]
pub fn FormInput(
    label: &'static str,
    name: &'static str,
    #[prop(optional)] placeholder: Option<&'static str>,
) -> impl IntoView {
    view! { <div><label for=name class="mb-1.5 block text-sm font-medium text-slate-700">{label}</label><input id=name name=name placeholder=placeholder.unwrap_or("") class="w-full rounded-xl border border-slate-300 px-3 py-2.5 text-sm outline-none focus:border-brand-500 focus:ring-2 focus:ring-brand-100"/></div> }
}

#[component]
pub fn Select(
    label: &'static str,
    name: &'static str,
    options: Vec<(String, String)>,
) -> impl IntoView {
    view! { <label class="flex items-center gap-2 text-sm text-slate-600"><span class="sr-only">{label}</span><select name=name class="rounded-xl border border-slate-200 bg-white px-3 py-2 text-sm outline-none focus:border-brand-500">{options.into_iter().map(|(value, text)| view! { <option value=value>{text}</option> }).collect_view()}</select></label> }
}

#[component]
pub fn Modal(title: &'static str, open: bool, children: Children) -> impl IntoView {
    view! { <div class:hidden=move || !open class="fixed inset-0 z-50 grid place-items-center bg-slate-950/50 p-4" role="dialog" aria-modal="true" aria-label=title><div class="w-full max-w-md rounded-2xl bg-white p-6 shadow-xl"><h2 class="text-lg font-bold">{title}</h2><div class="mt-4">{children()}</div></div></div> }
}

#[component]
pub fn Alert(message: &'static str) -> impl IntoView {
    view! { <div role="alert" class="rounded-xl border border-amber-200 bg-amber-50 px-4 py-3 text-sm text-amber-900">{message}</div> }
}

#[component]
pub fn Breadcrumb(items: Vec<(String, String)>) -> impl IntoView {
    view! { <nav aria-label="Breadcrumb"><ol class="flex flex-wrap items-center gap-2 text-sm text-slate-500">{items.into_iter().enumerate().map(|(index, (label, href))| view! { <li class="flex items-center gap-2">{if index > 0 { view! { <span aria-hidden="true">"/"</span> }.into_any() } else { view! { <span></span> }.into_any() }}<A href=href attr:class="hover:text-brand-700">{label}</A></li> }).collect_view()}</ol></nav> }
}

#[component]
pub fn Pagination(current: u32, total: u32) -> impl IntoView {
    view! { <nav class="mt-8 flex items-center justify-center gap-2" aria-label="Pagination"><button type="button" disabled=move || current <= 1 class="rounded-lg border border-slate-200 px-3 py-2 text-sm disabled:opacity-40">"Sebelumnya"</button><span class="px-3 text-sm text-slate-600">{format!("Halaman {current} dari {total}")}</span><button type="button" disabled=move || current >= total class="rounded-lg border border-slate-200 px-3 py-2 text-sm disabled:opacity-40">"Berikutnya"</button></nav> }
}

#[component]
pub fn LoadingSkeleton(count: u32) -> impl IntoView {
    view! { <div class="grid grid-cols-2 gap-4 md:grid-cols-4">{(0..count).map(|_| view! { <div class="animate-pulse"><div class="aspect-square rounded-2xl bg-slate-200"></div><div class="mt-3 h-3 w-1/3 rounded bg-slate-200"></div><div class="mt-2 h-4 w-3/4 rounded bg-slate-200"></div></div> }).collect_view()}</div> }
}

#[component]
pub fn EmptyState(title: &'static str, description: &'static str) -> impl IntoView {
    view! { <div class="my-12 rounded-2xl border border-dashed border-slate-300 bg-white px-6 py-12 text-center"><p class="text-lg font-semibold">{title}</p><p class="mt-2 text-sm text-slate-600">{description}</p></div> }
}

#[component]
fn StorefrontError() -> impl IntoView {
    view! { <section class="mx-auto max-w-7xl px-4 py-12 sm:px-6 lg:px-8"><Alert message="Katalog sedang tidak dapat dimuat. Silakan coba lagi nanti."/></section> }
}

fn product_query_from_params(params: &ParamsMap) -> ProductQuery {
    let parse_price = |key: &str| params.get(key).and_then(|value| value.parse::<i64>().ok());
    let sort = match params.get("sort").as_deref() {
        Some("price_asc") => ProductSort::PriceAsc,
        Some("price_desc") => ProductSort::PriceDesc,
        _ => ProductSort::Newest,
    };
    ProductQuery {
        search: params.get("q"),
        category_slug: params.get("category"),
        min_price: parse_price("min_price"),
        max_price: parse_price("max_price"),
        available_only: params
            .get("available")
            .is_some_and(|value| value == "1" || value == "true"),
        sort,
        page: params
            .get("page")
            .and_then(|value| value.parse().ok())
            .filter(|page| *page > 0)
            .unwrap_or(1),
        per_page: params
            .get("per_page")
            .and_then(|value| value.parse().ok())
            .filter(|per_page| (1..=48).contains(per_page))
            .unwrap_or(12),
    }
}

#[component]
fn ProductDetailPage() -> impl IntoView {
    let params = use_params_map();
    let product = Resource::new(
        move || params.get().get("slug").unwrap_or_default(),
        |slug| async move { get_product(slug).await },
    );
    view! {
        <main class="mx-auto min-h-[60vh] max-w-7xl px-4 py-10 sm:px-6 lg:px-8">
            <Suspense fallback=|| view! { <LoadingSkeleton count=2/> }>
                {move || product.get().map(|result| match result {
                    Ok(Some(product)) => view! { <ProductDetailView product/> }.into_any(),
                    Ok(None) => view! { <NotFound/> }.into_any(),
                    Err(_) => view! { <StorefrontError/> }.into_any(),
                })}
            </Suspense>
        </main>
    }
}

#[component]
#[allow(clippy::collapsible_if, clippy::unnecessary_map_or)]
fn ProductDetailView(product: ProductDetail) -> impl IntoView {
    let (selected, set_selected) = signal(0_usize);
    let (quantity, set_quantity) = signal(1_i32);
    let fallback = "https://placehold.co/800x800/png?text=Produk".to_owned();
    let first_image = product
        .images
        .first()
        .map(|image| image.image_url.clone())
        .unwrap_or(fallback.clone());
    let variants = product.variants.clone();
    let variants_for_price = variants.clone();
    let variants_for_stock = variants.clone();
    let variants_for_quantity = variants.clone();
    let variants_for_add = variants.clone();
    let variants_for_disabled = variants_for_add.clone();
    let cart_state = use_context::<CartState>().unwrap_or_default();
    let product_name = product.summary.name.clone();
    view! {
        <Breadcrumb items=vec![("Beranda".to_owned(), "/".to_owned()), ("Produk".to_owned(), "/products".to_owned()), (product.summary.name.clone(), format!("/products/{}", product.summary.slug))]/>
        <div class="mt-8 grid gap-10 lg:grid-cols-2">
            <div>
                <div class="aspect-square overflow-hidden rounded-3xl bg-slate-100"><img src=first_image alt=product.summary.name.clone() class="h-full w-full object-cover"/></div>
                <div class="mt-3 grid grid-cols-4 gap-3">{product.images.into_iter().map(|image| view! { <img src=image.image_url alt=image.alt_text class="aspect-square rounded-xl object-cover" loading="lazy"/> }).collect_view()}</div>
            </div>
            <section aria-labelledby="product-title">
                <p class="text-sm font-medium text-brand-700">{product.summary.category_name.unwrap_or_else(|| "Koleksi".to_owned())}</p>
                <h1 id="product-title" class="mt-2 text-3xl font-bold tracking-tight">{product_name}</h1>
                <p class="mt-4 text-2xl font-bold text-brand-700">{move || variants_for_price.get(selected.get()).map(|variant| format_idr(variant.price_idr)).unwrap_or_else(|| format_idr(product.summary.price_idr))}</p>
                <p class="mt-5 leading-7 text-slate-600">{product.summary.description.unwrap_or_else(|| "Produk pilihan untuk kebutuhan sehari-hari.".to_owned())}</p>
                <div class="mt-7">
                    <h2 class="text-sm font-semibold">"Pilih varian"</h2>
                    <div class="mt-3 flex flex-wrap gap-2">{variants.iter().enumerate().map(|(index, variant)| { let disabled = !variant.is_available; view! { <button type="button" disabled=disabled aria-pressed=move || selected.get() == index on:click=move |_| set_selected.set(index) class="rounded-xl border border-slate-300 px-4 py-2 text-sm disabled:cursor-not-allowed disabled:opacity-40">{variant.name.clone()}</button> } }).collect_view()}</div>
                </div>
                <p class="mt-4 text-sm text-slate-600">{move || variants_for_stock.get(selected.get()).map(|variant| if variant.is_available { format!("Stok tersedia: {}", variant.stock_quantity) } else { "Stok habis".to_owned() }).unwrap_or_else(|| "Varian belum tersedia".to_owned())}</p>
                <div class="mt-6 flex items-center gap-3"><label for="quantity" class="text-sm font-medium">"Jumlah"</label><div class="flex items-center rounded-xl border border-slate-300"><button type="button" aria-label="Kurangi jumlah" class="px-3 py-2" on:click=move |_| set_quantity.update(|value| *value = (*value - 1).max(1))>"âˆ’"</button><output id="quantity" class="min-w-10 text-center text-sm">{move || quantity.get()}</output><button type="button" aria-label="Tambah jumlah" class="px-3 py-2" on:click=move |_| set_quantity.update(|value| *value = (*value + 1).min(variants_for_quantity.get(selected.get()).map(|variant| variant.stock_quantity).unwrap_or(1)))>"+"</button></div></div>
                <button type="button" disabled=move || variants_for_disabled.get(selected.get()).map_or(true, |variant| !variant.is_available) class="mt-7 w-full rounded-xl bg-brand-600 px-5 py-3 font-semibold text-white hover:bg-brand-700 disabled:cursor-not-allowed disabled:opacity-60" on:click=move |_| { if let Some(variant) = variants_for_add.get(selected.get()) { if let Ok(id) = uuid::Uuid::parse_str(&variant.id) { cart_state.cart.update(|cart| { let _ = cart.add_variant(domain::ProductVariantId(id), quantity.get(), Some(variant.price_idr)); }); } } }>
                    "Tambah ke keranjang"
                </button>
            </section>
        </div>
    }
}

#[component]
fn CategoryPage() -> impl IntoView {
    let params = use_params_map();
    let products = Resource::new(
        move || params.get().get("slug").unwrap_or_default(),
        |slug| async move {
            list_products(ProductQuery {
                category_slug: Some(slug),
                page: 1,
                per_page: 24,
                ..ProductQuery::default()
            })
            .await
        },
    );
    view! {
        <main class="mx-auto min-h-[60vh] max-w-7xl px-4 py-10 sm:px-6 lg:px-8">
            <Breadcrumb items=vec![("Beranda".to_owned(), "/".to_owned()), ("Kategori".to_owned(), "/products".to_owned())]/>
            <h1 class="mt-8 text-3xl font-bold">"Kategori produk"</h1>
            <Suspense fallback=|| view! { <LoadingSkeleton count=8/> }>
                {move || products.get().map(|result| match result {
                    Ok(page) if page.items.is_empty() => view! { <EmptyState title="Kategori belum memiliki produk" description="Coba lihat kategori lainnya."/> }.into_any(),
                    Ok(page) => view! { <div class="mt-8 grid grid-cols-2 gap-4 md:grid-cols-3 lg:grid-cols-4">{page.items.into_iter().map(|product| view! { <ProductCard product/> }).collect_view()}</div> }.into_any(),
                    Err(_) => view! { <StorefrontError/> }.into_any(),
                })}
            </Suspense>
        </main>
    }
}

#[component]
fn AboutPage() -> impl IntoView {
    view! { <main class="mx-auto min-h-[60vh] max-w-3xl px-4 py-16 sm:px-6"><Breadcrumb items=vec![("Beranda".to_owned(), "/".to_owned()), ("Tentang Kami".to_owned(), "/tentang-kami".to_owned())]/><h1 class="mt-8 text-4xl font-bold">"Tentang Toko Rust"</h1><p class="mt-5 text-lg leading-8 text-slate-600">"Kami menghadirkan pengalaman belanja online yang sederhana, aman, dan nyaman untuk kebutuhan sehari-hari."</p></main> }
}

#[component]
fn CartPage() -> impl IntoView {
    let state = use_context::<CartState>().unwrap_or_default();
    let quote = Resource::new(
        move || state.cart.get(),
        |cart| async move { quote_cart(cart).await },
    );
    view! {
        <main class="mx-auto min-h-[60vh] max-w-4xl px-4 py-10 sm:px-6 lg:px-8">
            <Breadcrumb items=vec![("Beranda".to_owned(), "/".to_owned()), ("Keranjang".to_owned(), "/keranjang".to_owned())]/>
            <h1 class="mt-8 text-3xl font-bold">"Keranjang belanja"</h1>
            <Suspense fallback=|| view! { <LoadingSkeleton count=2/> }>
                {move || quote.get().map(|result| match result {
                    Err(_) => view! { <StorefrontError/> }.into_any(),
                    Ok(quote) if quote.items.is_empty() && quote.issues.is_empty() => view! { <><EmptyState title="Keranjang masih kosong" description="Tambahkan produk pilihanmu untuk mulai berbelanja."/><div class="text-center"><A href="/products" attr:class="inline-flex rounded-xl bg-brand-600 px-5 py-3 text-sm font-semibold text-white">"Mulai belanja"</A></div></> }.into_any(),
                    Ok(quote) => view! { <CartContents state quote/> }.into_any(),
                })}
            </Suspense>
        </main>
    }
}

#[component]
fn PrivateOrderPage() -> impl IntoView {
    let params = use_params_map();
    let query = use_query_map();
    let order = Resource::new(
        move || {
            (
                params.get().get("order_number").unwrap_or_default(),
                query.get().get("token").unwrap_or_default(),
            )
        },
        |(order_number, token)| async move { get_private_order(order_number, token).await },
    );
    view! {
        <main class="mx-auto min-h-[60vh] max-w-3xl px-4 py-10 sm:px-6 lg:px-8">
            <Suspense fallback=|| view! { <LoadingSkeleton count=1/> }>
                {move || order.get().map(|result| match result {
                    Ok(Some(receipt)) => view! { <section class="rounded-2xl border border-slate-200 bg-white p-6"><h1 class="text-2xl font-bold">"Detail pesanan"</h1><p class="mt-3">"Nomor pesanan: "<strong>{receipt.order_number}</strong></p><p class="mt-2">"Status: "{receipt.status}</p><p class="mt-2">"Pembayaran: "{receipt.payment_status}</p><p class="mt-4 text-xl font-bold text-brand-700">{format_idr(receipt.total_idr)}</p></section> }.into_any(),
                    _ => view! { <NotFound/> }.into_any(),
                })}
            </Suspense>
        </main>
    }
}

#[component]
#[allow(clippy::let_unit_value)]
fn CartContents(state: CartState, quote: CartQuote) -> impl IntoView {
    view! {
        <div class="mt-6 space-y-3">{quote.items.iter().map(|item| { let id = item.variant_id; view! { <article class="flex items-center justify-between gap-4 rounded-2xl border border-slate-200 bg-white p-4"><div><h2 class="font-semibold">{item.product_name.clone()}</h2><p class="text-sm text-slate-500">{format!("{} Â· {}", item.variant_name, item.sku)}</p><p class="mt-1 text-sm text-brand-700">{format_idr(item.unit_price_idr)}</p></div><div class="flex items-center gap-3"><label class="sr-only" for=format!("qty-{}", id.0)>"Jumlah"</label><input id=format!("qty-{}", id.0) type="number" min="1" max="99" value=item.quantity.to_string() on:change=move |event| { if let Ok(quantity) = event_target_value(&event).parse::<i32>() { let _ = state.cart.update(|cart| { let _ = cart.set_quantity(id, quantity); }); } } class="w-20 rounded-lg border border-slate-300 px-2 py-2 text-sm"/><button type="button" class="text-sm font-semibold text-red-600 hover:text-red-800" on:click=move |_| { let _ = state.cart.update(|cart| cart.remove(id)); } >"Hapus"</button></div></article> } }).collect_view()}</div>
        <div class="mt-4 space-y-2">{quote.issues.iter().map(|issue| { let id = issue.variant_id; let message = match issue.kind { CartIssueKind::Unavailable => "Produk ini sudah tidak tersedia.".to_owned(), CartIssueKind::InsufficientStock => format!("Stok berubah. Tersedia {} unit.", issue.available_quantity.unwrap_or(0)), CartIssueKind::PriceChanged => format!("Harga berubah menjadi {}.", issue.current_price_idr.map(format_idr).unwrap_or_else(|| "harga terbaru".to_owned())), CartIssueKind::InvalidQuantity => "Jumlah item tidak valid.".to_owned() }; view! { <div role="alert" class="flex items-center justify-between gap-3 rounded-xl border border-amber-200 bg-amber-50 px-4 py-3 text-sm text-amber-900"><span>{message}</span><button type="button" class="font-semibold underline" on:click=move |_| state.cart.update(|cart| cart.remove(id))>"Hapus"</button></div> } }).collect_view()}</div>
        <section class="mt-6 rounded-2xl border border-slate-200 bg-white p-5 text-right"><p class="text-sm text-slate-600">"Subtotal"</p><p class="mt-1 text-2xl font-bold text-brand-700">{format_idr(quote.subtotal_idr)}</p><p class="mt-2 text-xs text-slate-500">"Total akan divalidasi ulang saat checkout."</p></section>
        <div class="mt-5 text-right"><A href="/checkout" attr:class="inline-flex rounded-xl bg-brand-600 px-5 py-3 text-sm font-semibold text-white hover:bg-brand-700">"Lanjutkan ke checkout"</A></div>
    }
}

#[component]
fn CheckoutPage() -> impl IntoView {
    let state = use_context::<CartState>().unwrap_or_default();
    let (full_name, set_full_name) = signal(String::new());
    let (email, set_email) = signal(String::new());
    let (phone, set_phone) = signal(String::new());
    let (province, set_province) = signal(String::new());
    let (city, set_city) = signal(String::new());
    let (district, set_district) = signal(String::new());
    let (postal_code, set_postal_code) = signal(String::new());
    let (full_address, set_full_address) = signal(String::new());
    let (order_notes, set_order_notes) = signal(String::new());
    let (submitting, set_submitting) = signal(false);
    let (error, set_error) = signal(None::<String>);
    let (success, set_success) = signal(None::<CheckoutResult>);
    let (idempotency_key, _) = signal(uuid::Uuid::new_v4().to_string());
    view! {
        <main class="mx-auto min-h-[60vh] max-w-4xl px-4 py-10 sm:px-6 lg:px-8">
            <Breadcrumb items=vec![("Beranda".to_owned(), "/".to_owned()), ("Keranjang".to_owned(), "/keranjang".to_owned()), ("Checkout".to_owned(), "/checkout".to_owned())]/>
            {move || success.get().map(|result| { let private_url = format!("/pesanan/{}?token={}", result.order_number, result.access_token); view! { <section class="mt-8 rounded-2xl border border-emerald-200 bg-emerald-50 p-6"><h1 class="text-2xl font-bold text-emerald-900">"Pesanan berhasil dibuat"</h1><p class="mt-3 text-emerald-800">"Nomor pesanan Anda: "<strong>{result.order_number.clone()}</strong></p><p class="mt-2 text-sm text-emerald-800">"Silakan transfer sesuai total pesanan sebelum batas waktu pembayaran."</p><div class="mt-5 rounded-xl bg-white p-4 text-sm"><p class="font-semibold">"Instruksi pembayaran manual"</p><p class="mt-2">"Bank BCA Â· 1234567890 Â· Toko Online Rust"</p><p class="mt-1">"Jumlah transfer: "<strong>{format_idr(result.total.0)}</strong></p><a href=private_url class="mt-4 inline-flex font-semibold text-brand-700 underline">"Lihat detail pesanan"</a></div></section> }})}
            {move || if success.get().is_none() { view! { <form class="mt-8 space-y-6" on:submit=move |event| { event.prevent_default(); if submitting.get() { return; } set_submitting.set(true); set_error.set(None); let request = CheckoutRequest { cart: state.cart.get(), full_name: full_name.get(), email: email.get(), phone: phone.get(), shipping_address: ShippingAddress { province: province.get(), city: city.get(), district: district.get(), postal_code: postal_code.get(), full_address: full_address.get() }, order_notes: (!order_notes.get().trim().is_empty()).then(|| order_notes.get()), idempotency_key: idempotency_key.get() }; let state = state; leptos::task::spawn_local(async move { match create_order(request).await { Ok(result) => { state.cart.set(Cart::default()); set_success.set(Some(result)); }, Err(_) => set_error.set(Some("Checkout tidak dapat diproses. Periksa data, stok, lalu coba lagi.".to_owned())) } set_submitting.set(false); }); }>
                    <section class="rounded-2xl border border-slate-200 bg-white p-5"><h1 class="text-2xl font-bold">"Checkout tamu"</h1><p class="mt-2 text-sm text-slate-600">"Pengiriman dilakukan secara manual dengan biaya tetap. Detail pengiriman akan kami konfirmasi melalui kontak Anda."</p><div class="mt-5 grid gap-4 sm:grid-cols-2"><FormInputValue label="Nama lengkap" value=full_name set_value=set_full_name/><FormInputValue label="Email" value=email set_value=set_email/><FormInputValue label="Nomor telepon" value=phone set_value=set_phone/><FormInputValue label="Provinsi" value=province set_value=set_province/><FormInputValue label="Kota" value=city set_value=set_city/><FormInputValue label="Kecamatan" value=district set_value=set_district/><FormInputValue label="Kode pos" value=postal_code set_value=set_postal_code/></div><label class="mt-4 block"><span class="mb-1.5 block text-sm font-medium">"Alamat lengkap"</span><textarea required rows="4" on:input=move |event| set_full_address.set(event_target_value(&event)) class="w-full rounded-xl border border-slate-300 px-3 py-2.5 text-sm"></textarea></label><label class="mt-4 block"><span class="mb-1.5 block text-sm font-medium">"Catatan pesanan (opsional)"</span><textarea rows="3" on:input=move |event| set_order_notes.set(event_target_value(&event)) class="w-full rounded-xl border border-slate-300 px-3 py-2.5 text-sm"></textarea></label></section>
                    {move || error.get().map(|message| view! { <div role="alert" class="rounded-xl border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-800">{message}</div> })}
                    <button type="submit" disabled=move || submitting.get() class="w-full rounded-xl bg-brand-600 px-5 py-3 font-semibold text-white hover:bg-brand-700 disabled:opacity-60">{move || if submitting.get() { "Memproses..." } else { "Buat pesanan" }}</button>
                </form> }.into_any() } else { view! { <div></div> }.into_any() }}
        </main>
    }
}

#[component]
fn FormInputValue(
    label: &'static str,
    value: ReadSignal<String>,
    set_value: WriteSignal<String>,
) -> impl IntoView {
    view! { <label class="block"><span class="mb-1.5 block text-sm font-medium">{label}</span><input required value=move || value.get() on:input=move |event| set_value.set(event_target_value(&event)) class="w-full rounded-xl border border-slate-300 px-3 py-2.5 text-sm"/></label> }
}

#[component]
fn NotFound() -> impl IntoView {
    view! { <main class="mx-auto min-h-[60vh] max-w-3xl px-4 py-20 text-center"><h1 class="text-3xl font-bold">"Halaman tidak ditemukan"</h1><p class="mt-3 text-slate-600">"Maaf, halaman yang Anda cari tidak tersedia."</p><A href="/" attr:class="mt-6 inline-flex rounded-xl bg-brand-600 px-5 py-3 text-sm font-semibold text-white">"Kembali ke beranda"</A></main> }
}

fn format_idr(amount: i64) -> String {
    let digits = amount.to_string();
    let mut result = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            result.push('.');
        }
        result.push(digit);
    }
    format!("Rp{result}")
}

#[cfg(test)]
mod tests {
    use super::{format_idr, parse_stored_cart};

    #[test]
    fn format_idr_uses_indonesian_grouping() {
        assert_eq!(format_idr(0), "Rp0");
        assert_eq!(format_idr(1_234_567), "Rp1.234.567");
    }

    #[test]
    fn corrupted_stored_cart_falls_back_to_empty() {
        assert!(parse_stored_cart(Some("bukan-json")).items.is_empty());
        assert!(parse_stored_cart(None).items.is_empty());
    }
}

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn hydrate() {
    leptos::mount::hydrate_body(App);
}
