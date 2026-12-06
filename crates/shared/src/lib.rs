//! DTOs and safe types shared by server and browser code.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CatalogProduct {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub category_name: Option<String>,
    pub description: Option<String>,
    pub price_idr: i64,
    pub image_url: Option<String>,
}
