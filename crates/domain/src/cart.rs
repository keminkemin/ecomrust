use crate::ProductVariantId;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const MAX_CART_QUANTITY: i32 = 99;

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Cart {
    pub items: Vec<CartItem>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct CartItem {
    pub variant_id: ProductVariantId,
    pub quantity: i32,
    pub last_seen_price_idr: Option<i64>,
}

#[derive(Debug, Error, Eq, PartialEq)]
pub enum CartError {
    #[error("jumlah harus antara 1 dan {MAX_CART_QUANTITY}")]
    InvalidQuantity,
    #[error("jumlah keranjang melebihi batas")]
    QuantityOverflow,
}

impl Cart {
    pub fn add_variant(
        &mut self,
        variant_id: ProductVariantId,
        quantity: i32,
        last_seen_price_idr: Option<i64>,
    ) -> Result<(), CartError> {
        if !(1..=MAX_CART_QUANTITY).contains(&quantity) {
            return Err(CartError::InvalidQuantity);
        }
        if let Some(item) = self
            .items
            .iter_mut()
            .find(|item| item.variant_id == variant_id)
        {
            item.quantity = item
                .quantity
                .checked_add(quantity)
                .filter(|total| *total <= MAX_CART_QUANTITY)
                .ok_or(CartError::QuantityOverflow)?;
            item.last_seen_price_idr = last_seen_price_idr;
        } else {
            self.items.push(CartItem {
                variant_id,
                quantity,
                last_seen_price_idr,
            });
        }
        Ok(())
    }

    pub fn set_quantity(
        &mut self,
        variant_id: ProductVariantId,
        quantity: i32,
    ) -> Result<(), CartError> {
        if !(1..=MAX_CART_QUANTITY).contains(&quantity) {
            return Err(CartError::InvalidQuantity);
        }
        if let Some(item) = self
            .items
            .iter_mut()
            .find(|item| item.variant_id == variant_id)
        {
            item.quantity = quantity;
        }
        Ok(())
    }

    pub fn remove(&mut self, variant_id: ProductVariantId) {
        self.items.retain(|item| item.variant_id != variant_id);
    }

    pub fn item_count(&self) -> i32 {
        self.items
            .iter()
            .fold(0, |total, item| total.saturating_add(item.quantity))
    }
}

#[cfg(test)]
mod tests {
    use super::{Cart, CartError, MAX_CART_QUANTITY};
    use crate::ProductVariantId;
    use uuid::Uuid;

    #[test]
    fn duplicate_variants_are_merged() {
        let id = ProductVariantId(Uuid::new_v4());
        let mut cart = Cart::default();
        cart.add_variant(id, 2, Some(10_000))
            .expect("valid quantity");
        cart.add_variant(id, 3, Some(11_000))
            .expect("valid quantity");
        assert_eq!(cart.items.len(), 1);
        assert_eq!(cart.items[0].quantity, 5);
        assert_eq!(cart.items[0].last_seen_price_idr, Some(11_000));
    }

    #[test]
    fn quantities_are_bounded_and_items_can_be_removed() {
        let id = ProductVariantId(Uuid::new_v4());
        let mut cart = Cart::default();
        assert_eq!(
            cart.add_variant(id, 0, None),
            Err(CartError::InvalidQuantity)
        );
        cart.add_variant(id, MAX_CART_QUANTITY, None)
            .expect("maximum quantity is valid");
        assert_eq!(
            cart.add_variant(id, 1, None),
            Err(CartError::QuantityOverflow)
        );
        cart.remove(id);
        assert!(cart.items.is_empty());
    }
}
