use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct StoreSettingsInput {
    pub store_name: String,
    pub email: String,
    pub phone: String,
    pub whatsapp: String,
    pub bank_name: String,
    pub bank_account_number: String,
    pub bank_account_name: String,
    pub shipping_fee_idr: i64,
    pub logo_url: Option<String>,
}
impl StoreSettingsInput {
    pub fn validate(&self) -> bool {
        text(&self.store_name, 160)
            && self.email.contains('@')
            && self.email.len() <= 320
            && text(&self.phone, 40)
            && normalize_whatsapp(&self.whatsapp).is_some()
            && text(&self.bank_name, 160)
            && text(&self.bank_account_number, 80)
            && text(&self.bank_account_name, 160)
            && self.shipping_fee_idr >= 0
            && self.logo_url.as_ref().is_none_or(|v| valid_url(v))
    }
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ContentPageInput {
    pub slug: String,
    pub title: String,
    pub body: String,
    pub is_published: bool,
}
impl ContentPageInput {
    pub fn validate(&self) -> bool {
        !self.slug.is_empty()
            && self.slug.len() <= 80
            && self
                .slug
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            && text(&self.title, 240)
            && self.body.len() <= 100_000
            && !self.body.contains("<script")
            && !self.body.contains("javascript:")
    }
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BannerInput {
    pub title: String,
    pub subtitle: Option<String>,
    pub image_url: String,
    pub link_url: Option<String>,
    pub sort_order: i32,
    pub is_active: bool,
}
impl BannerInput {
    pub fn validate(&self) -> bool {
        text(&self.title, 240)
            && valid_url(&self.image_url)
            && self.link_url.as_ref().is_none_or(|v| valid_url(v))
            && self.sort_order >= 0
            && self.subtitle.as_ref().is_none_or(|v| v.len() <= 500)
    }
}
pub fn normalize_whatsapp(input: &str) -> Option<String> {
    let mut digits = input
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect::<String>();
    if input.trim_start().starts_with('+') && !digits.starts_with("62") {
        return None;
    }
    if digits.starts_with('0') {
        digits = format!("62{}", &digits[1..]);
    }
    if digits.len() >= 10 && digits.len() <= 15 && digits.starts_with("62") {
        Some(digits)
    } else {
        None
    }
}
pub fn whatsapp_url(input: &str) -> Option<String> {
    normalize_whatsapp(input).map(|v| format!("https://wa.me/{v}"))
}
fn text(value: &str, max: usize) -> bool {
    !value.trim().is_empty() && value.len() <= max
}
fn valid_url(value: &str) -> bool {
    (value.starts_with("https://") || value.starts_with("http://"))
        && !value.contains('<')
        && !value.contains('>')
        && value.len() <= 2048
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct FeaturedProductInput {
    pub product_id: Uuid,
    pub sort_order: i32,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn whatsapp_is_normalized() {
        assert_eq!(
            normalize_whatsapp("0812 3456 7890").as_deref(),
            Some("6281234567890")
        );
        assert!(normalize_whatsapp("javascript:alert(1)").is_none());
    }
    #[test]
    fn html_is_rejected() {
        let input = ContentPageInput {
            slug: "about".into(),
            title: "Tentang".into(),
            body: "<script>alert(1)</script>".into(),
            is_published: true,
        };
        assert!(!input.validate());
    }
}
