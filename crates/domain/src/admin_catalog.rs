use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProductInput {
    pub category_id: Option<Uuid>,
    pub name: String,
    pub slug: String,
    pub sku: String,
    pub description: Option<String>,
    pub base_price: i64,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct VariantInput {
    pub product_id: Uuid,
    pub name: String,
    pub sku: String,
    pub attributes: Value,
    pub price_override: Option<i64>,
    pub stock_quantity: i32,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CategoryInput {
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct InventoryAdjustment {
    pub variant_id: Uuid,
    pub quantity_change: i32,
    pub reason: String,
}

impl ProductInput {
    pub fn validate(&self) -> bool {
        valid_text(&self.name, 240)
            && valid_slug(&self.slug)
            && valid_text(&self.sku, 80)
            && self.base_price >= 0
            && self.description.as_ref().is_none_or(|v| v.len() <= 10_000)
    }
}
impl VariantInput {
    pub fn validate(&self) -> bool {
        valid_text(&self.name, 160)
            && valid_text(&self.sku, 80)
            && self.attributes.is_object()
            && self.price_override.is_none_or(|v| v >= 0)
            && self.stock_quantity >= 0
    }
}
impl CategoryInput {
    pub fn validate(&self) -> bool {
        valid_text(&self.name, 160)
            && valid_slug(&self.slug)
            && self.description.as_ref().is_none_or(|v| v.len() <= 10_000)
    }
}
impl InventoryAdjustment {
    pub fn validate(&self) -> bool {
        self.quantity_change != 0 && self.reason.trim().len() >= 3 && self.reason.len() <= 240
    }
}
fn valid_text(value: &str, max: usize) -> bool {
    let trimmed = value.trim();
    !trimmed.is_empty() && trimmed.len() <= max
}
fn valid_slug(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 240
        && value
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        && !value.starts_with('-')
        && !value.ends_with('-')
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inventory_rejects_zero() {
        let value = InventoryAdjustment {
            variant_id: Uuid::nil(),
            quantity_change: 0,
            reason: "restock".to_owned(),
        };
        assert!(!value.validate());
    }
}
