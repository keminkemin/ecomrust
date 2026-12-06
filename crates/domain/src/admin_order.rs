use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum AdminOrderStatus {
    PendingPayment,
    Paid,
    Processing,
    Shipped,
    Completed,
    Cancelled,
}

impl AdminOrderStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PendingPayment => "pending_payment",
            Self::Paid => "paid",
            Self::Processing => "processing",
            Self::Shipped => "shipped",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
        }
    }
    pub const fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::PendingPayment, Self::Paid | Self::Cancelled)
                | (Self::Paid, Self::Processing | Self::Cancelled)
                | (Self::Processing, Self::Shipped | Self::Cancelled)
                | (Self::Shipped, Self::Completed)
        )
    }
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pending_payment" => Some(Self::PendingPayment),
            "paid" | "confirmed" => Some(Self::Paid),
            "processing" => Some(Self::Processing),
            "shipped" => Some(Self::Shipped),
            "completed" => Some(Self::Completed),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TrackingUpdate {
    pub courier_name: String,
    pub tracking_number: String,
}

#[cfg(test)]
mod tests {
    use super::AdminOrderStatus::*;
    #[test]
    fn transitions_are_explicit() {
        assert!(PendingPayment.can_transition_to(Paid));
        assert!(Paid.can_transition_to(Processing));
        assert!(!Completed.can_transition_to(Processing));
        assert!(!PendingPayment.can_transition_to(Completed));
    }
}
