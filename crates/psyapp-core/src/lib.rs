//! Pure domain logic for PsyApp (`psyapp-core`).
//!
//! Architectural & Anneal Profile v1 invariants:
//! - `#![forbid(unsafe_code)]`
//! - Zero normal or build dependencies, zero async runtimes, zero FFI, zero UI crates.
//! - Timestamps are integer Unix epochs (`i64`).
//! - Monetary amounts are integer cents (`i64`).
//! - Verified kernels accept scalars or `Copy` values by value (pointer-free Profile v1).

#![forbid(unsafe_code)]

pub mod access;
pub mod money;
pub mod schedule;

pub use access::{DataTier, Role, can_access, can_access_raw};
pub use money::{MoneyCents, is_non_negative_cents, saturating_balance_cents};
pub use schedule::{TimeSlot, slots_overlap};

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn reception_cannot_access_tier2_clinical_data() {
        assert!(can_access(Role::Clinician, DataTier::Tier1Metadata));
        assert!(can_access(Role::Clinician, DataTier::Tier2Clinical));
        assert!(can_access(Role::Reception, DataTier::Tier1Metadata));
        assert!(!can_access(Role::Reception, DataTier::Tier2Clinical));
    }

    #[test]
    fn invalid_time_slot_rejected() {
        assert!(TimeSlot::new(100, 100).is_none());
        assert!(TimeSlot::new(200, 100).is_none());
        let valid = TimeSlot::new(100, 160).expect("valid slot");
        assert_eq!(valid.duration_secs(), Some(60));
    }

    proptest! {
        #[test]
        fn money_add_sub_roundtrip(
            a in -1_000_000_000i64..1_000_000_000,
            b in -1_000_000_000i64..1_000_000_000,
        ) {
            let ma = MoneyCents(a);
            let mb = MoneyCents(b);
            let sum = ma.checked_add(mb).unwrap();
            let back = sum.checked_sub(mb).unwrap();
            prop_assert_eq!(back, ma);
        }

        #[test]
        fn remaining_balance_is_always_non_negative(
            charged in i64::MIN..=i64::MAX,
            paid in i64::MIN..=i64::MAX,
        ) {
            let bal = saturating_balance_cents(charged, paid);
            prop_assert!(is_non_negative_cents(bal));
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
            prop_assert_eq!(a.overlaps(b), b.overlaps(a));
        }

        #[test]
        fn adjacent_slots_do_not_overlap(
            s in 0i64..10_000,
            d1 in 1i64..1_000,
            d2 in 1i64..1_000,
        ) {
            let a = TimeSlot::new(s, s + d1).unwrap();
            let b = TimeSlot::new(s + d1, s + d1 + d2).unwrap();
            prop_assert!(!a.overlaps(b));
        }

        #[test]
        fn unknown_roles_and_tiers_are_denied(role in 0u8..=255, tier in 0u8..=255) {
            let allowed = can_access_raw(role, tier);
            if tier == (DataTier::Tier2Clinical as u8) && role != (Role::Clinician as u8) {
                prop_assert!(!allowed);
            }
            if (role != 1 && role != 2) || (tier != 1 && tier != 2) {
                prop_assert!(!allowed);
            }
        }
    }
}
