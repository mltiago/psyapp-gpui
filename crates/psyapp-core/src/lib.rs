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
pub mod profile;
pub mod schedule;

pub use access::{DataTier, Role, can_access, can_access_raw};
pub use money::{MoneyCents, is_non_negative_cents, saturating_balance_cents};
pub use profile::{RegionProfile, may_delete_record_raw, min_retention_years_raw};
pub use schedule::{
    Appointment, AppointmentStatus, RecurrenceKind, SECONDS_PER_BIWEEK, SECONDS_PER_DAY,
    SECONDS_PER_WEEK, TimeSlot, next_occurrence_epoch, slots_overlap,
};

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

    #[test]
    fn appointment_conflicts_ignore_cancelled() {
        let slot = TimeSlot::new(1_000, 4_000).expect("valid slot");
        let a = Appointment {
            id: 1,
            client_id: 10,
            slot,
            recurrence: RecurrenceKind::Weekly,
            status: AppointmentStatus::Scheduled,
            fee_cents: 15_000,
        };
        let b_cancelled = Appointment {
            id: 2,
            client_id: 11,
            slot,
            recurrence: RecurrenceKind::None,
            status: AppointmentStatus::Cancelled,
            fee_cents: 15_000,
        };
        let b_active = Appointment {
            id: 3,
            status: AppointmentStatus::Scheduled,
            ..b_cancelled
        };
        assert!(!a.conflicts_with(a));
        assert!(!a.conflicts_with(b_cancelled));
        assert!(a.conflicts_with(b_active));
    }

    #[test]
    fn weekly_recurrence_preserves_duration() {
        let slot = TimeSlot::new(1_700_000_000, 1_700_003_000).expect("valid slot");
        let a = Appointment {
            id: 1,
            client_id: 10,
            slot,
            recurrence: RecurrenceKind::Weekly,
            status: AppointmentStatus::Scheduled,
            fee_cents: 20_000,
        };
        let next = a.next_occurrence(2).expect("next weekly slot");
        assert_eq!(next.id, 2);
        assert_eq!(next.slot.start_epoch, slot.start_epoch + SECONDS_PER_WEEK);
        assert_eq!(next.slot.duration_secs(), slot.duration_secs());
        assert_eq!(next.status, AppointmentStatus::Scheduled);
        assert!(next_occurrence_epoch(1_700_000_000, 0).is_none());
        assert!(next_occurrence_epoch(i64::MAX, 1).is_none());
    }

    #[test]
    fn regulatory_profiles_and_retention_guard() {
        let all = [
            RegionProfile::BrCfpLgpd,
            RegionProfile::UsHipaa,
            RegionProfile::EuGdpr,
            RegionProfile::InDpdp,
            RegionProfile::GbUkGdpr,
            RegionProfile::CaPipeda,
            RegionProfile::JpAppi,
        ];
        assert_eq!(all.len(), 7);
        for profile in all {
            let years = profile.min_retention_years();
            assert!(years >= 5);
            assert!(!profile.may_delete_record(years - 1));
            assert!(profile.may_delete_record(years));
        }
        assert_eq!(RegionProfile::BrCfpLgpd.currency_symbol(), "R$");
        assert_eq!(RegionProfile::BrCfpLgpd.min_retention_years(), 5);
        assert!(!may_delete_record_raw(99, 6));
        assert!(may_delete_record_raw(99, 7));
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
