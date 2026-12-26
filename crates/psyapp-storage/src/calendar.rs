//! Privacy-preserving calendar event title builder for Google Calendar & Outlook.
//!
//! Enforces `references/architecture.md`: external calendars receive ONLY the
//! time slot plus either a completely anonymous title (`"Appointment"`) or at
//! most client initials (e.g., `"A.C."`) — never full `Client` identity or
//! clinical data.

/// Clinician-configured privacy mode for external calendar sync.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarPrivacyMode {
    /// Emits only a generic anonymous title (e.g., `"Appointment"`).
    Anonymous = 0,
    /// Emits at most the client's initials (e.g., `"A.C."`).
    InitialsOnly = 1,
}

/// Builds the safe external calendar title for Google Calendar / Outlook.
///
/// Guarantees that full names and extra clinical text are never emitted.
pub fn build_calendar_event_title(
    mode: CalendarPrivacyMode,
    client_display_name: &str,
    generic_label: &str,
) -> String {
    match mode {
        CalendarPrivacyMode::Anonymous => generic_label.to_string(),
        CalendarPrivacyMode::InitialsOnly => {
            let mut initials = String::new();
            for word in client_display_name.split_whitespace() {
                if let Some(ch) = word.chars().next() {
                    if ch.is_alphabetic() {
                        for upper in ch.to_uppercase() {
                            initials.push(upper);
                        }
                        initials.push('.');
                    }
                }
            }
            if initials.is_empty() {
                generic_label.to_string()
            } else {
                initials
            }
        }
    }
}
