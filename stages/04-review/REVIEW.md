# Stage 04 — Architecture, Security & Verification Review

> Status: **Foundation Review Complete** (visual polish, live OS keyring/OAuth2, and final Anneal `Proof.lean` discharge tracked below).

## 1. Automated Verification Summary

- **ICM Link & Contract Check (`_tools/links.py`):** PASS (0 broken links).
- **Unit & Property Tests:** **20/20 PASS** (`psyapp-core`: 10, `psyapp-storage`: 8, `psyapp-docs`: 2).
- **Clippy (`-D warnings`):** PASS (0 warnings, 0 errors across all 3 library crates).
- **Anti-Suppression / Anti-Bypass (`_tools/verify.sh`):** PASS (0 `#[allow(...)]`, 0 `#[ignore]`, 0 `sorry`/`admit`/`axiom`, `#![forbid(unsafe_code)]` enforced on all 3 library crates, 0 WebView dependencies, 0 forbidden purple/indigo hex tokens).

## 2. Architecture & Security Audit

| Area | Status | Notes |
|------|--------|-------|
| Zero-Knowledge At Rest (`SQLCipher` + `ChaCha20-Poly1305` + `Argon2id`) | PASS | Verified on disk with wrong-key rejection and `zeroize`. |
| Tier 1 / Tier 2 RBAC Isolation | PASS | `Reception` denied `Records`, `Reports`, and `Audit Log` in both memory and SQLCipher stores. |
| Immutable Reports & Audit Log | PASS | Plain `INSERT` enforces `AlreadyExists` on duplicate report IDs; `audit_events` is append-only. |
| Compiled-In Regulatory Profiles (`BR`, `US`, `EU`, `IN`, `GB`, `CA`, `JP`) | PASS | Typed Rust constants in `psyapp-core::profile` with minimum retention deletion guard. |
| Calendar Privacy (Google & Outlook) | PASS | `psyapp_storage::calendar::build_calendar_event_title` outputs only `"Appointment"` or initials (never full name/clinical data). |
| Secure Document Templates (`psyapp-docs`) | PASS | Embedded `.typ` templates with strict JSON escaping; zero WebView. |
| Post-Quantum Readiness | DOCUMENTED | At-rest 256-bit symmetric + Argon2id are PQ-resistant; hybrid `ML-KEM-768 + X25519` & `ML-DSA` required for future Server Mode. |

## 3. Open Items Before Production Release (Honest Tracking)

1. **Google Anneal (`Proof.lean`):** `body1_exec`, `body2_exec`, and `body0_exec` remain open (zero `sorry`s); run full kernel-checked CI on a Linux host with `bwrap` or Landlock ABI >= 3.
2. **OS Keyring & Passphrase Input UI:** Replace prototype passphrase constant in `src/main.rs` with real masked text input + native `keyring` / biometric adapter.
3. **Live OAuth2 Calendar Sync:** Connect `calendar.rs` payload builder to Google Calendar API and Microsoft Graph API (Outlook).
4. **Embedded `typst` PDF Compilation:** Wire `REPORT_TEMPLATE` / `RECEIPT_TEMPLATE` + JSON bindings to `typst` crate when shipping PDF export.
5. **Visual Polish (M3):** Apply [references/design-system.md](../../references/design-system.md) tokens across all 6 `gpui-kit` views.
