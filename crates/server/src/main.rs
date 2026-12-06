use std::{env, net::SocketAddr, str::FromStr};

use anyhow::{Context, Result};
use app::App;
use application::{AuthRepository, AuthenticateAdmin, hex_hash};
use axum::{
    Router,
    body::Body,
    extract::{ConnectInfo, Form, FromRef, State},
    http::{Method, Request, StatusCode, header},
    middleware::{Next, from_fn_with_state},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use infrastructure::connect_pool;
use leptos_axum::{LeptosRoutes, generate_route_list};
use leptos_config::LeptosOptions;
use serde::Deserialize;
use sqlx::PgPool;
use tracing::info;

#[derive(Clone)]
struct AppState {
    pool: PgPool,
    leptos_options: LeptosOptions,
    secure_cookies: bool,
}

impl FromRef<AppState> for LeptosOptions {
    fn from_ref(state: &AppState) -> Self {
        state.leptos_options.clone()
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    init_tracing();
    let database_url = env::var("DATABASE_URL").context("DATABASE_URL wajib dikonfigurasi")?;
    let pool = connect_pool(&database_url).context("pool PostgreSQL gagal dibuat")?;
    let host = env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned());
    let port = env::var("APP_PORT").unwrap_or_else(|_| "3000".to_owned());
    let address =
        SocketAddr::from_str(&format!("{host}:{port}")).context("APP_HOST/APP_PORT tidak valid")?;
    let options = LeptosOptions::builder()
        .output_name("rust-ecommerce")
        .site_root("target/site")
        .site_pkg_dir("pkg")
        .build();
    let routes = generate_route_list(App);
    let state = AppState {
        pool,
        leptos_options: options.clone(),
        secure_cookies: env::var("APP_ENV")
            .map(|v| v == "production")
            .unwrap_or(false),
    };
    let router = Router::new()
        .route("/health", get(health))
        .route("/admin/login", post(login))
        .route("/admin/logout", post(logout))
        .route("/admin/products", post(create_product))
        .route("/admin/inventory/adjust", post(adjust_inventory))
        .route("/admin/products/deactivate", post(deactivate_product))
        .route("/admin/categories", post(create_category))
        .route("/admin/variants", post(create_variant))
        .route("/admin/orders/transition", post(transition_order))
        .route("/admin/orders/tracking", post(update_order_tracking))
        .route("/admin/settings", post(update_settings))
        .route("/admin/content", post(update_content))
        .route("/admin/banners", post(update_banner))
        .leptos_routes(&state, routes, App)
        .layer(from_fn_with_state(state.clone(), admin_guard))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .context("gagal bind HTTP listener")?;
    info!(%address, "server berjalan");
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .context("server berhenti dengan error")
}

#[derive(Deserialize)]
struct LoginForm {
    email: String,
    password: String,
}
#[derive(Deserialize)]
struct ProductForm {
    name: String,
    slug: String,
    sku: String,
    base_price: i64,
    description: Option<String>,
    category_id: Option<uuid::Uuid>,
}
#[derive(Deserialize)]
struct InventoryForm {
    variant_id: uuid::Uuid,
    quantity_change: i32,
    reason: String,
}
#[derive(Deserialize)]
struct DeactivateForm {
    id: uuid::Uuid,
}
#[derive(Deserialize)]
struct CategoryForm {
    name: String,
    slug: String,
    description: Option<String>,
}
#[derive(Deserialize)]
struct VariantForm {
    product_id: uuid::Uuid,
    name: String,
    sku: String,
    attributes: Option<String>,
    price_override: Option<i64>,
    stock_quantity: i32,
}
#[derive(Deserialize)]
struct OrderActionForm {
    order_id: uuid::Uuid,
    action: String,
    note: Option<String>,
}
#[derive(Deserialize)]
struct TrackingForm {
    order_id: uuid::Uuid,
    courier_name: String,
    tracking_number: String,
}
#[derive(Deserialize)]
struct SettingsForm {
    store_name: String,
    email: String,
    phone: String,
    whatsapp: String,
    bank_name: String,
    bank_account_number: String,
    bank_account_name: String,
    shipping_fee_idr: i64,
    logo_url: Option<String>,
}
#[derive(Deserialize)]
struct ContentForm {
    slug: String,
    title: String,
    body: String,
    is_published: Option<String>,
}
#[derive(Deserialize)]
struct BannerForm {
    title: String,
    subtitle: Option<String>,
    image_url: String,
    link_url: Option<String>,
    sort_order: i32,
    is_active: Option<String>,
}

fn cookie_value(request: &Request<Body>, name: &str) -> Option<String> {
    cookie_pair(request.headers().get(header::COOKIE)?.to_str().ok()?, name)
}
fn cookie_pair(raw: &str, name: &str) -> Option<String> {
    raw.split(';').find_map(|part| {
        let mut pair = part.trim().splitn(2, '=');
        (pair.next()? == name).then(|| pair.next().unwrap_or_default().to_owned())
    })
}
fn cookie_header(name: &str, value: &str, http_only: bool, secure: bool, max_age: i64) -> String {
    format!(
        "{name}={value}; Path=/; SameSite=Lax; Max-Age={max_age}{}{}",
        if http_only { "; HttpOnly" } else { "" },
        if secure { "; Secure" } else { "" }
    )
}

async fn login(
    State(state): State<AppState>,
    ConnectInfo(address): ConnectInfo<SocketAddr>,
    headers: axum::http::HeaderMap,
    Form(form): Form<LoginForm>,
) -> Response {
    let repository = infrastructure::repositories::AuthRepositoryAdapter::new(state.pool.clone());
    if let Some(old_token) = headers
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| cookie_pair(value, "admin_session"))
    {
        let _ = repository.invalidate_session(&hex_hash(&old_token)).await;
    }
    let service = AuthenticateAdmin::new(repository);
    let agent = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok());
    match service
        .execute(
            domain::LoginRequest {
                email: form.email,
                password: form.password,
            },
            time::OffsetDateTime::now_utc(),
            Some(&address.ip().to_string()),
            agent,
        )
        .await
    {
        Ok(session) => {
            let mut response = Redirect::to("/admin").into_response();
            let h = response.headers_mut();
            if let Ok(v) = cookie_header(
                "admin_session",
                &session.session_token,
                true,
                state.secure_cookies,
                28_800,
            )
            .parse()
            {
                h.append(header::SET_COOKIE, v);
            }
            if let Ok(v) = cookie_header(
                "admin_csrf",
                &session.csrf_token,
                false,
                state.secure_cookies,
                28_800,
            )
            .parse()
            {
                h.append(header::SET_COOKIE, v);
            }
            response
        }
        Err(_) => Redirect::to("/admin/login?error=1").into_response(),
    }
}

async fn logout(State(state): State<AppState>, request: Request<Body>) -> Response {
    let valid_origin = request
        .headers()
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .map(|origin| {
            env::var("APP_BASE_URL")
                .map(|base| origin.trim_end_matches('/') == base.trim_end_matches('/'))
                .unwrap_or(false)
        })
        .unwrap_or(false);
    let csrf_matches = request
        .headers()
        .get("x-csrf-token")
        .and_then(|v| v.to_str().ok())
        .zip(cookie_value(&request, "admin_csrf"))
        .map(|(header, cookie)| header == cookie)
        .unwrap_or(false);
    if !valid_origin && !csrf_matches {
        return (StatusCode::FORBIDDEN, "permintaan tidak diizinkan").into_response();
    }
    if let Some(token) = cookie_value(&request, "admin_session") {
        let repository =
            infrastructure::repositories::AuthRepositoryAdapter::new(state.pool.clone());
        let _ = repository.audit(None, "logout", None, None).await;
        let _ = repository.invalidate_session(&hex_hash(&token)).await;
    }
    let mut response = Redirect::to("/admin/login").into_response();
    if let Ok(v) = "admin_session=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax".parse() {
        response.headers_mut().append(header::SET_COOKIE, v);
    }
    response
}

async fn create_product(State(state): State<AppState>, request: Request<Body>) -> Response {
    let (parts, body) = request.into_parts();
    let principal = parts.extensions.get::<domain::AdminPrincipal>().copied();
    let form = match axum::body::to_bytes(body, 64 * 1024)
        .await
        .ok()
        .and_then(|bytes| serde_urlencoded::from_bytes::<ProductForm>(&bytes).ok())
    {
        Some(form) => form,
        None => return (StatusCode::BAD_REQUEST, "data produk tidak valid").into_response(),
    };
    let Some(principal) = principal else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let input = domain::ProductInput {
        category_id: form.category_id,
        name: form.name,
        slug: form.slug,
        sku: form.sku,
        description: form.description,
        base_price: form.base_price,
    };
    let repository =
        infrastructure::repositories::AdminCatalogRepositoryAdapter::new(state.pool.clone());
    match application::CreateProduct(repository).execute(input).await {
        Ok(_) => {
            let audit_repository =
                infrastructure::repositories::AuthRepositoryAdapter::new(state.pool.clone());
            let _ = audit_repository
                .audit(Some(principal.id), "product_created", None, None)
                .await;
            Redirect::to("/admin/products").into_response()
        }
        Err(_) => (StatusCode::BAD_REQUEST, "produk tidak dapat disimpan").into_response(),
    }
}

async fn adjust_inventory(State(state): State<AppState>, request: Request<Body>) -> Response {
    let (parts, body) = request.into_parts();
    let Some(principal) = parts.extensions.get::<domain::AdminPrincipal>().copied() else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let form = match axum::body::to_bytes(body, 32 * 1024)
        .await
        .ok()
        .and_then(|bytes| serde_urlencoded::from_bytes::<InventoryForm>(&bytes).ok())
    {
        Some(form) => form,
        None => return (StatusCode::BAD_REQUEST, "data stok tidak valid").into_response(),
    };
    let input = domain::InventoryAdjustment {
        variant_id: form.variant_id,
        quantity_change: form.quantity_change,
        reason: form.reason,
    };
    let repository =
        infrastructure::repositories::AdminCatalogRepositoryAdapter::new(state.pool.clone());
    match application::AdjustInventory(repository)
        .execute(principal.id, input)
        .await
    {
        Ok(_) => {
            let audit_repository =
                infrastructure::repositories::AuthRepositoryAdapter::new(state.pool.clone());
            let _ = audit_repository
                .audit(Some(principal.id), "inventory_adjusted", None, None)
                .await;
            Redirect::to("/admin/inventory").into_response()
        }
        Err(application::AdminCatalogError::InsufficientStock) => {
            (StatusCode::CONFLICT, "stok tidak mencukupi").into_response()
        }
        Err(_) => (StatusCode::BAD_REQUEST, "penyesuaian stok tidak valid").into_response(),
    }
}

async fn deactivate_product(State(state): State<AppState>, request: Request<Body>) -> Response {
    let (parts, body) = request.into_parts();
    let Some(principal) = parts.extensions.get::<domain::AdminPrincipal>().copied() else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(form) = axum::body::to_bytes(body, 8 * 1024)
        .await
        .ok()
        .and_then(|bytes| serde_urlencoded::from_bytes::<DeactivateForm>(&bytes).ok())
    else {
        return (StatusCode::BAD_REQUEST, "data tidak valid").into_response();
    };
    let repository =
        infrastructure::repositories::AdminCatalogRepositoryAdapter::new(state.pool.clone());
    match application::AdminCatalogRepository::set_product_active(&repository, form.id, false).await
    {
        Ok(true) => {
            let audit =
                infrastructure::repositories::AuthRepositoryAdapter::new(state.pool.clone());
            let _ = audit
                .audit(Some(principal.id), "product_deactivated", None, None)
                .await;
            Redirect::to("/admin/products").into_response()
        }
        Ok(false) => StatusCode::NOT_FOUND.into_response(),
        Err(_) => (StatusCode::BAD_REQUEST, "produk tidak dapat dinonaktifkan").into_response(),
    }
}

async fn create_category(State(state): State<AppState>, request: Request<Body>) -> Response {
    let (parts, body) = request.into_parts();
    let Some(principal) = parts.extensions.get::<domain::AdminPrincipal>().copied() else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(form) = axum::body::to_bytes(body, 32 * 1024)
        .await
        .ok()
        .and_then(|bytes| serde_urlencoded::from_bytes::<CategoryForm>(&bytes).ok())
    else {
        return (StatusCode::BAD_REQUEST, "data kategori tidak valid").into_response();
    };
    let input = domain::CategoryInput {
        name: form.name,
        slug: form.slug,
        description: form.description,
    };
    if !input.validate() {
        return (StatusCode::BAD_REQUEST, "kategori tidak valid").into_response();
    }
    let repository =
        infrastructure::repositories::AdminCatalogRepositoryAdapter::new(state.pool.clone());
    match application::AdminCatalogRepository::create_category(&repository, &input).await {
        Ok(_) => {
            let audit =
                infrastructure::repositories::AuthRepositoryAdapter::new(state.pool.clone());
            let _ = audit
                .audit(Some(principal.id), "category_created", None, None)
                .await;
            Redirect::to("/admin/categories").into_response()
        }
        Err(_) => (StatusCode::BAD_REQUEST, "kategori tidak dapat disimpan").into_response(),
    }
}

async fn create_variant(State(state): State<AppState>, request: Request<Body>) -> Response {
    let (parts, body) = request.into_parts();
    let Some(principal) = parts.extensions.get::<domain::AdminPrincipal>().copied() else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(form) = axum::body::to_bytes(body, 32 * 1024)
        .await
        .ok()
        .and_then(|bytes| serde_urlencoded::from_bytes::<VariantForm>(&bytes).ok())
    else {
        return (StatusCode::BAD_REQUEST, "data varian tidak valid").into_response();
    };
    let attributes = form
        .attributes
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .ok()
        .flatten()
        .unwrap_or_else(|| serde_json::json!({}));
    let input = domain::VariantInput {
        product_id: form.product_id,
        name: form.name,
        sku: form.sku,
        attributes,
        price_override: form.price_override,
        stock_quantity: form.stock_quantity,
    };
    let repository =
        infrastructure::repositories::AdminCatalogRepositoryAdapter::new(state.pool.clone());
    match application::AdminCatalogRepository::create_variant(&repository, &input).await {
        Ok(_) => {
            let audit =
                infrastructure::repositories::AuthRepositoryAdapter::new(state.pool.clone());
            let _ = audit
                .audit(Some(principal.id), "variant_created", None, None)
                .await;
            Redirect::to("/admin/products").into_response()
        }
        Err(_) => (StatusCode::BAD_REQUEST, "varian tidak dapat disimpan").into_response(),
    }
}

async fn transition_order(State(state): State<AppState>, request: Request<Body>) -> Response {
    let (parts, body) = request.into_parts();
    let Some(principal) = parts.extensions.get::<domain::AdminPrincipal>().copied() else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(form) = axum::body::to_bytes(body, 16 * 1024)
        .await
        .ok()
        .and_then(|bytes| serde_urlencoded::from_bytes::<OrderActionForm>(&bytes).ok())
    else {
        return (StatusCode::BAD_REQUEST, "aksi order tidak valid").into_response();
    };
    let target = match form.action.as_str() {
        "paid" => domain::AdminOrderStatus::Paid,
        "processing" => domain::AdminOrderStatus::Processing,
        "shipped" => domain::AdminOrderStatus::Shipped,
        "completed" => domain::AdminOrderStatus::Completed,
        "cancelled" => domain::AdminOrderStatus::Cancelled,
        _ => return (StatusCode::BAD_REQUEST, "status tidak valid").into_response(),
    };
    let repository =
        infrastructure::repositories::AdminCatalogRepositoryAdapter::new(state.pool.clone());
    match application::OrderStateMachine(repository)
        .transition(principal.id, form.order_id, target, form.note)
        .await
    {
        Ok(_) => Redirect::to("/admin/orders").into_response(),
        Err(error) if error == "invalid_transition" => {
            (StatusCode::CONFLICT, "transisi status tidak diizinkan").into_response()
        }
        Err(_) => (StatusCode::BAD_REQUEST, "order tidak dapat diperbarui").into_response(),
    }
}

async fn update_order_tracking(State(state): State<AppState>, request: Request<Body>) -> Response {
    let (parts, body) = request.into_parts();
    let Some(principal) = parts.extensions.get::<domain::AdminPrincipal>().copied() else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(form) = axum::body::to_bytes(body, 16 * 1024)
        .await
        .ok()
        .and_then(|bytes| serde_urlencoded::from_bytes::<TrackingForm>(&bytes).ok())
    else {
        return (StatusCode::BAD_REQUEST, "data tracking tidak valid").into_response();
    };
    let repository =
        infrastructure::repositories::AdminCatalogRepositoryAdapter::new(state.pool.clone());
    let input = domain::TrackingUpdate {
        courier_name: form.courier_name,
        tracking_number: form.tracking_number,
    };
    match application::UpdateTrackingNumber(repository)
        .execute(principal.id, form.order_id, input)
        .await
    {
        Ok(true) => Redirect::to("/admin/orders").into_response(),
        Ok(false) => StatusCode::NOT_FOUND.into_response(),
        Err(_) => (StatusCode::BAD_REQUEST, "tracking tidak valid").into_response(),
    }
}

async fn update_settings(State(state): State<AppState>, request: Request<Body>) -> Response {
    let (parts, body) = request.into_parts();
    let Some(principal) = parts.extensions.get::<domain::AdminPrincipal>().copied() else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(f) = axum::body::to_bytes(body, 64 * 1024)
        .await
        .ok()
        .and_then(|b| serde_urlencoded::from_bytes::<SettingsForm>(&b).ok())
    else {
        return (StatusCode::BAD_REQUEST, "pengaturan tidak valid").into_response();
    };
    let input = domain::StoreSettingsInput {
        store_name: f.store_name,
        email: f.email,
        phone: f.phone,
        whatsapp: f.whatsapp,
        bank_name: f.bank_name,
        bank_account_number: f.bank_account_number,
        bank_account_name: f.bank_account_name,
        shipping_fee_idr: f.shipping_fee_idr,
        logo_url: f.logo_url,
    };
    let repo = infrastructure::repositories::AdminCatalogRepositoryAdapter::new(state.pool.clone());
    match application::UpdateStoreSettings(repo)
        .execute(principal.id, input)
        .await
    {
        Ok(()) => Redirect::to("/admin/settings").into_response(),
        Err(_) => (StatusCode::BAD_REQUEST, "pengaturan tidak valid").into_response(),
    }
}
async fn update_content(State(state): State<AppState>, request: Request<Body>) -> Response {
    let (parts, body) = request.into_parts();
    let Some(principal) = parts.extensions.get::<domain::AdminPrincipal>().copied() else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(f) = axum::body::to_bytes(body, 128 * 1024)
        .await
        .ok()
        .and_then(|b| serde_urlencoded::from_bytes::<ContentForm>(&b).ok())
    else {
        return (StatusCode::BAD_REQUEST, "konten tidak valid").into_response();
    };
    let input = domain::ContentPageInput {
        slug: f.slug,
        title: f.title,
        body: f.body,
        is_published: f.is_published.is_some(),
    };
    let repo = infrastructure::repositories::AdminCatalogRepositoryAdapter::new(state.pool.clone());
    match application::ManageContentPage(repo)
        .execute(principal.id, input)
        .await
    {
        Ok(_) => Redirect::to("/admin/content").into_response(),
        Err(_) => (StatusCode::BAD_REQUEST, "konten tidak valid").into_response(),
    }
}
async fn update_banner(State(state): State<AppState>, request: Request<Body>) -> Response {
    let (parts, body) = request.into_parts();
    let Some(principal) = parts.extensions.get::<domain::AdminPrincipal>().copied() else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(f) = axum::body::to_bytes(body, 32 * 1024)
        .await
        .ok()
        .and_then(|b| serde_urlencoded::from_bytes::<BannerForm>(&b).ok())
    else {
        return (StatusCode::BAD_REQUEST, "banner tidak valid").into_response();
    };
    let input = domain::BannerInput {
        title: f.title,
        subtitle: f.subtitle,
        image_url: f.image_url,
        link_url: f.link_url,
        sort_order: f.sort_order,
        is_active: f.is_active.is_some(),
    };
    let repo = infrastructure::repositories::AdminCatalogRepositoryAdapter::new(state.pool.clone());
    match application::ManageBanner(repo)
        .execute(principal.id, input)
        .await
    {
        Ok(_) => Redirect::to("/admin/banners").into_response(),
        Err(_) => (StatusCode::BAD_REQUEST, "banner tidak valid").into_response(),
    }
}

async fn admin_guard(
    State(state): State<AppState>,
    request: Request<Body>,
    next: Next,
) -> Response {
    let path = request.uri().path().to_owned();
    if !path.starts_with("/admin") || path == "/admin/login" {
        return next.run(request).await;
    }
    if request.method() != Method::GET && request.method() != Method::HEAD {
        let origin_ok = request
            .headers()
            .get(header::ORIGIN)
            .and_then(|v| v.to_str().ok())
            .and_then(|origin| {
                env::var("APP_BASE_URL")
                    .ok()
                    .map(|base| origin.trim_end_matches('/') == base.trim_end_matches('/'))
            })
            .unwrap_or(false);
        let csrf_ok = request
            .headers()
            .get("x-csrf-token")
            .and_then(|v| v.to_str().ok())
            .zip(cookie_value(&request, "admin_csrf"))
            .map(|(a, b)| a == b)
            .unwrap_or(false);
        if !origin_ok && !csrf_ok {
            return (StatusCode::FORBIDDEN, "permintaan tidak diizinkan").into_response();
        }
    }
    let Some(token) = cookie_value(&request, "admin_session") else {
        let repository =
            infrastructure::repositories::AuthRepositoryAdapter::new(state.pool.clone());
        let _ = repository
            .audit(None, "authorization_denied", None, None)
            .await;
        return Redirect::to("/admin/login").into_response();
    };
    let repository = infrastructure::repositories::AuthRepositoryAdapter::new(state.pool.clone());
    let session = repository
        .find_session(&hex_hash(&token))
        .await
        .unwrap_or_default();
    let Some(session) = session else {
        return Redirect::to("/admin/login").into_response();
    };
    if path == "/admin/settings/users" && !session.principal.role.can_manage_users() {
        let _ = repository
            .audit(
                Some(session.principal.id),
                "authorization_denied",
                None,
                None,
            )
            .await;
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut request = request;
    request.extensions_mut().insert(session.principal);
    next.run(request).await
}

async fn health(State(state): State<AppState>) -> impl IntoResponse {
    match sqlx::query("SELECT 1").execute(&state.pool).await {
        Ok(_) => (StatusCode::OK, "ok"),
        Err(error) => {
            tracing::warn!(error = %error, "health check database gagal");
            (StatusCode::SERVICE_UNAVAILABLE, "database unavailable")
        }
    }
}

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .compact()
        .init();
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "gagal memasang handler Ctrl-C");
        }
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => tracing::error!(%error, "gagal memasang handler SIGTERM"),
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    info!("shutdown signal diterima");
}
