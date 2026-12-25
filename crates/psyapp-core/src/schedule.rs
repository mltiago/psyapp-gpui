//! Pure scalar scheduling intervals (Unix epoch seconds, Anneal Profile v1 compatible).

/// Half-open time interval `[start_epoch, end_epoch)` in Unix seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeSlot {
    pub start_epoch: i64,
    pub end_epoch: i64,
}

impl TimeSlot {
    /// Constructs a valid non-empty time slot where `end_epoch > start_epoch`.
    pub const fn new(start_epoch: i64, end_epoch: i64) -> Option<Self> {
        if end_epoch > start_epoch {
            Some(Self {
                start_epoch,
                end_epoch,
            })
        } else {
            None
        }
    }

    /// Returns `true` if `self` overlaps with `other` (passed by value for Profile v1).
    pub const fn overlaps(self, other: Self) -> bool {
        slots_overlap(
            self.start_epoch,
            self.end_epoch,
            other.start_epoch,
            other.end_epoch,
        )
    }

    /// Checked duration in seconds.
    pub const fn duration_secs(self) -> Option<i64> {
        self.end_epoch.checked_sub(self.start_epoch)
    }
}

/// Pure scalar half-open interval overlap check (Anneal Profile v1 target).
///
/// Adjacent intervals `[a, b)` and `[b, c)` do NOT overlap.
pub const fn slots_overlap(start_a: i64, end_a: i64, start_b: i64, end_b: i64) -> bool {
    start_a < end_b && start_b < end_a
}
