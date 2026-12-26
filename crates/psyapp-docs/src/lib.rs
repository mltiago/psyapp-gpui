//! Secure document & PDF template binding layer for PsyApp (`psyapp-docs`).
//!
//! Security rules (see `references/complementary-stack.md`):
//! - Zero WebView / headless browser dependencies.
//! - `#![forbid(unsafe_code)]`
//! - Versioned `.typ` templates are embedded at compile time.
//! - User strings are strictly JSON-escaped into structured data bindings;
//!   never interpolated directly into Typst source code.

#![forbid(unsafe_code)]

use psyapp_core::RegionProfile;

/// Embedded versioned Typst template for immutable psychological reports.
pub const REPORT_TEMPLATE: &str = include_str!("../templates/report.typ");
/// Embedded versioned Typst template for billing receipts.
pub const RECEIPT_TEMPLATE: &str = include_str!("../templates/receipt.typ");

/// Structured input for a psychological report document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportDocument {
    pub title: String,
    pub client_ref: String,
    pub body: String,
    pub issued_epoch: i64,
    pub region: RegionProfile,
}

/// Structured input for a payment receipt document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiptDocument {
    pub receipt_id: u64,
    pub client_ref: String,
    pub amount_cents: i64,
    pub issued_epoch: i64,
    pub region: RegionProfile,
}

/// Escapes a string strictly for JSON string literals (preventing injection).
fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 2);
    out.push('"');
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Serializes a `ReportDocument` into a safe JSON binding payload for `REPORT_TEMPLATE`.
pub fn report_bindings_json(doc: &ReportDocument) -> String {
    format!(
        "{{\"title\":{},\"region_code\":{},\"client_ref\":{},\"issued_epoch\":{},\"min_retention_years\":{},\"body\":{}}}",
        json_escape(&doc.title),
        json_escape(doc.region.code()),
        json_escape(&doc.client_ref),
        doc.issued_epoch,
        doc.region.min_retention_years(),
        json_escape(&doc.body),
    )
}

/// Serializes a `ReceiptDocument` into a safe JSON binding payload for `RECEIPT_TEMPLATE`.
pub fn receipt_bindings_json(doc: &ReceiptDocument) -> String {
    let sign = if doc.amount_cents < 0 { "-" } else { "" };
    let abs = doc.amount_cents.unsigned_abs();
    let amount_formatted = format!("{sign}{}.{:02}", abs / 100, abs % 100);
    format!(
        "{{\"receipt_id\":{},\"region_code\":{},\"client_ref\":{},\"currency_symbol\":{},\"amount_formatted\":{},\"issued_epoch\":{}}}",
        doc.receipt_id,
        json_escape(doc.region.code()),
        json_escape(&doc.client_ref),
        json_escape(doc.region.currency_symbol()),
        json_escape(&amount_formatted),
        doc.issued_epoch,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_bindings_escape_untrusted_markup_and_quotes() {
        let doc = ReportDocument {
            title: "Evaluation \"v1\"".into(),
            client_ref: "A.C.".into(),
            body: "#include \"/etc/passwd\"\nLine 2".into(),
            issued_epoch: 1_798_376_400,
            region: RegionProfile::BrCfpLgpd,
        };
        let json = report_bindings_json(&doc);
        assert!(json.contains("\"title\":\"Evaluation \\\"v1\\\"\""));
        assert!(json.contains("\"region_code\":\"BR-CFP/LGPD\""));
        assert!(json.contains("\"min_retention_years\":5"));
        assert!(json.contains("\\\"/etc/passwd\\\"\\nLine 2"));
        assert!(REPORT_TEMPLATE.contains("json(\"data.json\")"));
    }

    #[test]
    fn receipt_bindings_format_cents_and_currency() {
        let doc = ReceiptDocument {
            receipt_id: 42,
            client_ref: "Client #101".into(),
            amount_cents: 18_050,
            issued_epoch: 1_798_376_400,
            region: RegionProfile::BrCfpLgpd,
        };
        let json = receipt_bindings_json(&doc);
        assert!(json.contains("\"receipt_id\":42"));
        assert!(json.contains("\"currency_symbol\":\"R$\""));
        assert!(json.contains("\"amount_formatted\":\"180.50\""));
        assert!(RECEIPT_TEMPLATE.contains("json(\"data.json\")"));
    }
}
