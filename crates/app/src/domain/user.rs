//! File: crates/app/src/domain/user.rs
//! Summary: Shared user domain types.
//! Comment: Keep external account-state mapping stable even if DB storage evolves later.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum AccountStatus {
    Active,
    Disabled,
    Unverified,
    Deleted,
}

impl AccountStatus {
    pub fn from_db_code(code: i16) -> Self {
        match code {
            1 => Self::Active,
            2 => Self::Disabled,
            3 => Self::Unverified,
            4 => Self::Deleted,
            _ => Self::Disabled,
        }
    }

    pub fn as_code(&self) -> i16 {
        match self {
            Self::Active => 1,
            Self::Disabled => 2,
            Self::Unverified => 3,
            Self::Deleted => 4,
        }
    }
}
