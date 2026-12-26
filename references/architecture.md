# Architecture — PsyApp (`psyapp-gpui`)

> Status: **Locked (`02-architecture`, reconciled for ICM + Anneal)**. Decisions originate in [stages/01-discovery/decisions.md](../stages/01-discovery/decisions.md).

## 1. Workspace & Crate Topology (Anneal MIR Isolation)

PsyApp separates pure verifiable domain rules from I/O, crypto, PDF generation, and UI:

```text
psyapp-gpui (root binary — gpui-kit UI & application shell)
  ├── psyapp-core     (pure, zero-dependency domain kernel — Anneal Profile v1 verified)
  ├── psyapp-storage  (Phase 2 adapter — SQLCipher, Argon2id, ChaCha20-Poly1305, keyring, sync)
  └── psyapp-docs     (Phase 3 adapter — embedded Typst PDF generation for Reports & Billing)
```

### Architectural Boundaries (Non-Negotiable)
1. **Zero WebView / Browser Runtimes:** No `webview`, `wry`, `tauri`, `cef`, or headless browser dependencies anywhere in the workspace.
2. **Pure Core (`crates/psyapp-core`):** Zero normal or build dependencies, zero async runtimes, zero FFI, zero UI crates. All timestamps cross the core boundary as integer Unix epochs (`i64`); all money crosses as integer cents (`i64`). See [anneal-verification.md](anneal-verification.md).
3. **UI Boundary:** UI views communicate exclusively through repository/service traits (`PracticeStore`) — never directly with SQLite, OS keyring, or HTTP.

### Multi-Platform & Multi-Screen Targets
- **Shared Core & Storage:** `psyapp-core` and `psyapp-storage` remain 100% UI-agnostic across all 5 target platforms (Windows, macOS, Linux Wayland, Android, iOS).
- **Desktop (Primary):** `gpui-kit` on Windows, macOS, and Linux (Wayland), using responsive Taffy Flexbox layouts (multi-pane on wide screens, collapsible navigation on narrow windows).
- **Mobile (Android & iOS):** Track `gpui_ios` (experimental official backend) and `gpui-mobile` (community `gpui::Platform` backend for iOS Metal / Android Vulkan) as the primary pure-Rust path. Retain native UI (`Kotlin/Compose`, `Swift/SwiftUI`) via `UniFFI` as the production fallback if GPUI mobile is not yet mature at release time.

## 2. Core Stack (Reconciled)

Full crate matrix and feature flags live in [complementary-stack.md](complementary-stack.md).

- **UI:** `gpui-kit` (Rust + GPUI, native desktop).
- **Domain & Time:** `psyapp-core` (pure integer epochs & cents) + `jiff` at the adapter/UI boundary for timezone-aware recurrence and DST-safe conversions + `uuid` (v7) for time-ordered IDs.
- **Persistence & Zero-Knowledge (Adapters):** `rusqlite` (`bundled-sqlcipher`), `keyring`, `argon2` (Argon2id), `chacha20poly1305` (AEAD envelopes), `zeroize`.
- **Documents (Adapters):** `typst` (embedded library) with versioned `.typ` templates fed by typed JSON/dictionary bindings.
- **Network & Integrations (Adapters):** `reqwest` + `tokio`, `oauth2` (PKCE for Google Calendar).
- **Verification & Supply-Chain:** `proptest`, `cargo-anneal` (Lean 4 formal verification), `cargo-nextest`, `cargo-clippy`, `cargo-audit`, `cargo-deny`.

## 3. Deployment Topology

- **Solo Mode (Single Device):** 100% offline/local with full encrypted SQLCipher database.
- **Server Mode (Client-Server):** Central server + desktop `gpui-kit` clients with offline/sync (migration from Solo preserves full history because clinical payloads are already encrypted at the client).

## 4. Security Model (Unified Two-Tier Zero-Knowledge)

- **Tier 1 (Database-Level):** Local SQLite encrypted via `SQLCipher`; master key stored in the OS keyring (`keyring`).
- **Tier 2 (Record-Level Envelope Encryption):** Clinician Master Key derived via `Argon2id` encrypts clinical notes (`Records`) and draft/final `Reports` with `ChaCha20-Poly1305` before storage or sync.
- **Role Isolation:** Reception/administrative roles may access Tier 1 scheduling and billing metadata, never Tier 2 clinical blobs (enforced in `psyapp_core::access`).
- **Blind Server:** In Server mode, the server stores only encrypted envelopes + minimal structural metadata.
- **Google & Outlook Calendar Privacy:** Sends only time slot + either a completely anonymous title (e.g., `"Appointment"`) or at most client initials (e.g., `"A.C."`), configurable by the clinician — never full `Client` identity or clinical data.
- **Zero-Knowledge Backup & Recovery:** Single-file encrypted export (`.psyapp-backup` via `Argon2id` + `ChaCha20-Poly1305`) safe for USB drives or consumer cloud storage, paired with a printable paper Recovery Kit.
- **Biometric Unlock (Optional):** OS-native fingerprint/face unlock (Touch ID, Windows Hello, `fprintd`) only unlocks the key stored in the OS vault (`keyring`) for daily convenience; it never replaces the master passphrase or Recovery Kit.
- **Post-Quantum Readiness:** At-rest encryption (`SQLCipher` AES-256, `ChaCha20-Poly1305` 256-bit, `Argon2id`) is already quantum-resistant (symmetric 256-bit / memory-hard KDF). For future Server Mode key exchange and sync, use hybrid post-quantum cryptography (`ML-KEM-768` + `X25519`) and NIST-standard signatures (`ML-DSA`) to mitigate "harvest now, decrypt later" attacks.
- **Screen & Input Privacy:** Enable OS-native capture protection where supported (`WDA_EXCLUDEFROMCAPTURE` on Windows, `NSWindow.sharingType = .none` on macOS, `FLAG_SECURE` on Android, background blur overlay on iOS, Wayland isolation on Linux), inactivity auto-lock, and clipboard auto-clear for copied clinical text. Key/plaintext buffers are cleared in memory via `zeroize`.

## 5. Domain Scope (v1) & Modularity

- **Canonical Term:** `Client` (UI label configurable in Preferences).
- **In-Scope Modules:** `Schedule`, `Clients`, `Records`, `Reports` (immutable), `Billing`, `Settings`.
- **Out of Scope (v1):** Telehealth, Patient Portal.
- **No Dynamic Executable Plugins:** Eliminates arbitrary code execution in a zero-knowledge client.
- **Compiled-In Regulatory Profiles:** Regional/professional rules (currency, minimum retention period, privacy framework) are compiled directly into the binary as typed Rust constants — never loaded from loose external config files at runtime. Wave 1 priority list (Brazil + top FOSS contributor regions):
  1. `BR` — `BR-CFP/LGPD` (`pt-BR`, `BRL`)
  2. `US` — `US-HIPAA` (`en-US`, `USD`)
  3. `EU` (`DE`, `FR`, `ES`, `PT`, `NL`, ...) — `EU-GDPR` (`de`, `fr`, `es`, `pt-PT`, `en`, `EUR`)
  4. `IN` — `IN-DPDP` (`en-IN`, `INR`)
  5. `GB` — `UK-GDPR` (`en-GB`, `GBP`)
  6. `CA` — `CA-PIPEDA` (`en-CA` / `fr-CA`, `CAD`)
  7. `JP` — `JP-APPI` (`ja-JP`, `JPY`)
- **Preferences & Templates in Encrypted DB:** User preferences (language, `Client` UI label, Google/Outlook anonymous vs initials mode) and editable Markdown/text clinical templates are stored strictly inside the encrypted `SQLCipher` database and treated as plain data (never executed as code).
- **Mandatory Language Selection:** Chosen on first start.
