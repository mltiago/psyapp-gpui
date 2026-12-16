//! Pure domain logic for PsyApp (`psyapp-core`).
//!
//! Invariants:
//! - Zero async runtimes, zero FFI, zero UI dependencies.
//! - Timestamps are integer epochs (`i64`).
//! - Monetary amounts are integer cents (`i64`).

/// Monetary amount in integer cents (e.g. `15000` = R$ 150,00).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct MoneyCents(pub i64);

impl MoneyCents {
    pub const ZERO: Self = Self(0);

    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }

    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.0.checked_sub(other.0).map(Self)
    }
}

/// Time slot represented as `[start_epoch, end_epoch)` in Unix seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeSlot {
    pub start_epoch: i64,
    pub end_epoch: i64,
}

impl TimeSlot {
    pub fn new(start_epoch: i64, end_epoch: i64) -> Option<Self> {
        if end_epoch > start_epoch {
            Some(Self {
                start_epoch,
                end_epoch,
            })
        } else {
            None
        }
    }

    /// Returns `true` if `self` overlaps with `other` (half-open intervals).
    pub fn overlaps(&self, other: &Self) -> bool {
        self.start_epoch < other.end_epoch && other.start_epoch < self.end_epoch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn money_add_sub_roundtrip(a in -1_000_000_000i64..1_000_000_000, b in -1_000_000_000i64..1_000_000_000) {
            let ma = MoneyCents(a);
            let mb = MoneyCents(b);
            let sum = ma.checked_add(mb).unwrap();
            let back = sum.checked_sub(mb).unwrap();
            prop_assert_eq!(back, ma);
        }

        #[test]
        fn slot_overlap_is_symmetric(
            s1 in 0i64..10_000,
            d1 in 1i64..1_000,
            s2 in 0i64..10_000,
            d2 in 1i64..1_000,
        ) {
            let a = TimeSlot::new(s1, s1 + d1).unwrap();
            let b = TimeSlot::new(s2, s2 + d2).unwrap();
            prop_assert_eq!(a.overlaps(&b), b.overlaps(&a));
        }

        #[test]
        fn adjacent_slots_do_not_overlap(s in 0i64..10_000, d1 in 1i64..1_000, d2 in 1i64..1_000) {
            let a = TimeSlot::new(s, s + d1).unwrap();
            let b = TimeSlot::new(s + d1, s + d1 + d2).unwrap();
            prop_assert!(!a.overlaps(&b));
        }
    }
}
