use anyhow::{Context, Result};
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, SaltString, rand_core::OsRng},
};
use clap::Parser;
use sqlx::PgPool;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, env = "ADMIN_NAME")]
    name: String,
    #[arg(long, env = "ADMIN_EMAIL")]
    email: String,
    #[arg(long, env = "ADMIN_PASSWORD")]
    password: String,
    #[arg(long, env = "ADMIN_ROLE", default_value = "admin")]
    role: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    let args = Args::parse();
    if args.password.len() < 12 || !matches!(args.role.as_str(), "admin" | "super_admin") {
        anyhow::bail!(
            "ADMIN_PASSWORD minimal 12 karakter dan ADMIN_ROLE harus admin atau super_admin"
        );
    }
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(args.password.as_bytes(), &salt)
        .map_err(|error| anyhow::anyhow!("gagal melakukan hash password: {error:?}"))?
        .to_string();
    let url = std::env::var("DATABASE_URL").context("DATABASE_URL wajib dikonfigurasi")?;
    let pool = PgPool::connect(&url)
        .await
        .context("gagal terhubung ke PostgreSQL")?;
    sqlx::query("INSERT INTO admin_users (name,email,password_hash,role) VALUES ($1,$2,$3,$4) ON CONFLICT (email) DO UPDATE SET name=EXCLUDED.name,password_hash=EXCLUDED.password_hash,role=EXCLUDED.role,updated_at=now()")
        .bind(args.name.trim()).bind(args.email.trim().to_lowercase()).bind(hash).bind(args.role).execute(&pool).await.context("gagal menyimpan akun admin")?;
    println!("Akun admin berhasil disiapkan.");
    Ok(())
}
