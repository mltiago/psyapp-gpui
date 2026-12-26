//! Pure scalar scheduling intervals and appointments (Unix epoch seconds, Anneal Profile v1 compatible).

/// Seconds in a standard 24-hour day (UTC / epoch math).
pub const SECONDS_PER_DAY: i64 = 86_400;
/// Seconds in one week (`7 * 86_400`).
pub const SECONDS_PER_WEEK: i64 = 7 * SECONDS_PER_DAY;
/// Seconds in two weeks (`14 * 86_400`).
pub const SECONDS_PER_BIWEEK: i64 = 14 * SECONDS_PER_DAY;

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

/// Recurrence cadence for a scheduled appointment.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecurrenceKind {
    None = 0,
    Weekly = 1,
    Biweekly = 2,
}

impl RecurrenceKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "One-time",
            Self::Weekly => "Weekly",
            Self::Biweekly => "Biweekly",
        }
    }
}

/// Pure scalar recurrence stepper (Anneal Profile v1 compatible).
///
/// Returns the next occurrence's start epoch using checked integer arithmetic,
/// or `None` for non-recurring (`0`), unknown codes, or overflow.
pub const fn next_occurrence_epoch(start_epoch: i64, recurrence_code: u8) -> Option<i64> {
    match recurrence_code {
        1 => start_epoch.checked_add(SECONDS_PER_WEEK),
        2 => start_epoch.checked_add(SECONDS_PER_BIWEEK),
        _ => None,
    }
}

/// Lifecycle status of an appointment.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppointmentStatus {
    Scheduled = 1,
    Completed = 2,
    Cancelled = 3,
    NoShow = 4,
}

impl AppointmentStatus {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Scheduled => "Scheduled",
            Self::Completed => "Completed",
            Self::Cancelled => "Cancelled",
            Self::NoShow => "No-show",
        }
    }

    pub const fn is_active(self) -> bool {
        matches!(self, Self::Scheduled | Self::Completed)
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Scheduled => Self::Completed,
            Self::Completed => Self::Cancelled,
            Self::Cancelled => Self::NoShow,
            Self::NoShow => Self::Scheduled,
        }
    }
}

/// Pure scalar appointment record (passed by value for Anneal Profile v1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Appointment {
    pub id: u64,
    pub client_id: u64,
    pub slot: TimeSlot,
    pub recurrence: RecurrenceKind,
    pub status: AppointmentStatus,
    pub fee_cents: i64,
}

impl Appointment {
    /// Returns `true` if two distinct active appointments overlap in time.
    pub const fn conflicts_with(self, other: Self) -> bool {
        self.id != other.id
            && self.status.is_active()
            && other.status.is_active()
            && self.slot.overlaps(other.slot)
    }

    /// Generates the next recurring appointment slot, if recurring and valid.
    pub const fn next_occurrence(self, next_id: u64) -> Option<Self> {
        let next_start = match next_occurrence_epoch(self.slot.start_epoch, self.recurrence as u8) {
            Some(v) => v,
            None => return None,
        };
        let duration = match self.slot.duration_secs() {
            Some(d) => d,
            None => return None,
        };
        let next_end = match next_start.checked_add(duration) {
            Some(e) => e,
            None => return None,
        };
        let next_slot = match TimeSlot::new(next_start, next_end) {
            Some(s) => s,
            None => return None,
        };
        Some(Self {
            id: next_id,
            client_id: self.client_id,
            slot: next_slot,
            recurrence: self.recurrence,
            status: AppointmentStatus::Scheduled,
            fee_cents: self.fee_cents,
        })
    }
}
