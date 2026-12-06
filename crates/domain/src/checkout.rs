use crate::Cart;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Money(pub i64);

impl Money {
    pub fn new(amount: i64) -> Result<Self, CheckoutValidationError> {
        if amount < 0 {
            Err(CheckoutValidationError::InvalidAmount)
        } else {
            Ok(Self(amount))
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum OrderStatus {
    PendingPayment,
    Confirmed,
    Processing,
    Shipped,
    Completed,
    Cancelled,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum PaymentStatus {
    Unpaid,
    Pending,
    Paid,
    Failed,
    Refunded,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct ShippingAddress {
    pub province: String,
    pub city: String,
    pub district: String,
    pub postal_code: String,
    pub full_address: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CheckoutRequest {
    pub cart: Cart,
    pub full_name: String,
    pub email: String,
    pub phone: String,
    pub shipping_address: ShippingAddress,
    pub order_notes: Option<String>,
    pub idempotency_key: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CheckoutResult {
    pub order_number: String,
    pub access_token: String,
    pub subtotal: Money,
    pub shipping_fee: Money,
    pub total: Money,
    pub payment_deadline: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct InventoryReservation {
    pub variant_id: crate::ProductVariantId,
    pub quantity: i32,
}

#[derive(Debug, Error, Eq, PartialEq)]
pub enum CheckoutValidationError {
    #[error("keranjang kosong")]
    EmptyCart,
    #[error("data checkout tidak valid")]
    InvalidField,
    #[error("nominal tidak valid")]
    InvalidAmount,
}

impl CheckoutRequest {
    pub fn validate(&self) -> Result<(), CheckoutValidationError> {
        let fields = [
            self.full_name.trim(),
            self.email.trim(),
            self.phone.trim(),
            self.shipping_address.province.trim(),
            self.shipping_address.city.trim(),
            self.shipping_address.district.trim(),
            self.shipping_address.postal_code.trim(),
            self.shipping_address.full_address.trim(),
            self.idempotency_key.trim(),
        ];
        if self.cart.items.is_empty() || fields.iter().any(|field| field.is_empty()) {
            return Err(if self.cart.items.is_empty() {
                CheckoutValidationError::EmptyCart
            } else {
                CheckoutValidationError::InvalidField
            });
        }
        if self.full_name.len() > 160
            || self.email.len() > 320
            || self.phone.len() > 40
            || self.shipping_address.province.len() > 120
            || self.shipping_address.city.len() > 120
            || self.shipping_address.district.len() > 120
            || self.shipping_address.postal_code.len() > 10
            || self.shipping_address.full_address.len() > 1000
            || self.idempotency_key.len() > 128
            || !(self.email.contains('@')
                && self
                    .email
                    .rfind('.')
                    .is_some_and(|position| position > self.email.find('@').unwrap_or(0)))
            || !self
                .shipping_address
                .postal_code
                .chars()
                .all(|character| character.is_ascii_digit())
        {
            return Err(CheckoutValidationError::InvalidField);
        }
        if self
            .order_notes
            .as_ref()
            .is_some_and(|notes| notes.len() > 1000)
        {
            return Err(CheckoutValidationError::InvalidField);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{CheckoutRequest, CheckoutValidationError, ShippingAddress};
    use crate::Cart;

    fn request() -> CheckoutRequest {
        CheckoutRequest {
            cart: Cart::default(),
            full_name: "Nama Pembeli".to_owned(),
            email: "pembeli@example.com".to_owned(),
            phone: "08123456789".to_owned(),
            shipping_address: ShippingAddress {
                province: "Jawa Barat".to_owned(),
                city: "Bandung".to_owned(),
                district: "Coblong".to_owned(),
                postal_code: "40132".to_owned(),
                full_address: "Alamat lengkap".to_owned(),
            },
            order_notes: None,
            idempotency_key: "checkout-123456".to_owned(),
        }
    }

    #[test]
    fn empty_cart_is_rejected_before_database_access() {
        assert_eq!(
            request().validate(),
            Err(CheckoutValidationError::EmptyCart)
        );
    }
}
