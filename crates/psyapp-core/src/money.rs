//! Pure scalar monetary arithmetic (integer cents, Anneal Profile v1 compatible).

/// Monetary amount in integer cents (e.g. `15000` = 150.00 in minor currency units).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct MoneyCents(pub i64);

impl MoneyCents {
    pub const ZERO: Self = Self(0);

    /// Overflow-checked addition without closures for clean MIR capture.
    pub const fn checked_add(self, other: Self) -> Option<Self> {
        match self.0.checked_add(other.0) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    /// Overflow-checked subtraction without closures for clean MIR capture.
    pub const fn checked_sub(self, other: Self) -> Option<Self> {
        match self.0.checked_sub(other.0) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }

    /// Remaining unpaid balance, floored at zero (never negative, never overflows).
    pub const fn remaining_balance(self, paid: Self) -> Self {
        Self(saturating_balance_cents(self.0, paid.0))
    }
}

/// Pure scalar check for non-negative cent amounts (Anneal Profile v1 target).
pub const fn is_non_negative_cents(cents: i64) -> bool {
    cents >= 0
}

/// Computes remaining unpaid balance in cents, floored at `0` (Anneal Profile v1 target).
pub const fn saturating_balance_cents(charged: i64, paid: i64) -> i64 {
    if charged <= 0 || paid >= charged {
        0
    } else {
        let diff = charged.saturating_sub(paid);
        if diff < 0 { 0 } else { diff }
    }
}
