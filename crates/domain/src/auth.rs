use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum AdminRole {
    SuperAdmin,
    Admin,
}

impl AdminRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SuperAdmin => "super_admin",
            Self::Admin => "admin",
        }
    }
    pub fn can_manage_users(self) -> bool {
        matches!(self, Self::SuperAdmin)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AdminPrincipal {
    pub id: Uuid,
    pub role: AdminRole,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

impl LoginRequest {
    pub fn is_valid(&self) -> bool {
        self.email.trim().len() >= 3
            && self.email.len() <= 320
            && !self.password.is_empty()
            && self.password.len() <= 256
    }
}
