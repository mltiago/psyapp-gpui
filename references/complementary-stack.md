---
document_type: architectural-reference
target_project: psyapp-gpui
icm_layer: Layer 3 (references/complementary-stack.md)
status: locked-reference
compliance_scope: LGPD, CFP (Conselho Federal de Psicologia)
---

# Complementary Stack & Guardrails (`psyapp-gpui`)

> Companion to [architecture.md](architecture.md) and [anneal-verification.md](anneal-verification.md). Lists approved crates, feature flags, and phased rollout gates.

## 1. Mandatory Invariants (DO NOT VIOLATE)

1. **Zero WebView / Browser Runtimes:** Never introduce `webview`, `wry`, `tauri`, `cef`, or headless browser dependencies for UI or PDF rendering.
2. **Anneal MIR Isolation:** Keep `crates/psyapp-core` 100% free of normal/build dependencies, async runtimes, FFI bindings (`rusqlite`, `keyring`), and UI crates (`gpui-kit`). Storage, crypto, and PDF libraries live strictly in adapter crates (`psyapp-storage`, `psyapp-docs`, or root UI crate).
3. **Scalar-Friendly Domain Types:** Represent timestamps as integer epochs (`i64`) at the `psyapp-core` boundary, converting to/from `jiff` types only in adapter/UI layers. Represent monetary amounts (`Billing`) exclusively as integer cents (`i64`).

## 2. Approved Crate Matrix

| Domain | Crate / Tool | Feature Flags / Config | Target Crate(s) | Architectural Role |
| :--- | :--- | :--- | :--- | :--- |
| **Encrypted DB** | `rusqlite` | `features = ["bundled-sqlcipher"]` | `psyapp-storage` | Local-first SQLite persistence with transparent 256-bit AES encryption at rest. |
| **Sync Engine** | `libsql` | Optional / Phase 3 | `psyapp-storage` | Embedded SQLite-compatible engine enabling optional multi-clinician replication. |
| **Envelope Crypto** | `argon2`, `chacha20poly1305`, `zeroize` | Pure Rust implementations | `psyapp-storage` (`Records`, `Reports`) | Per-clinician passphrase key derivation, AEAD encryption, and secret zeroization. |
| **OS Key Vault** | `keyring` (`keyring-rs`) | Native OS backends | `psyapp-storage` (`Settings`) | Stores DB master key and credentials in OS keyring (Secret Service, Keychain, WinCred). |
| **PDF Generation** | `typst` | Embedded library crate | `psyapp-docs` (`Reports`, `Billing`) | Compiles `.typ` templates to print-ready PDFs in-process without external binaries. |
| **Date & Time** | `jiff` | Default features | Root UI / adapters (`Schedule`) | Timezone-aware recurring session math and DST-safe conversions. |
| **Identifiers** | `uuid` | `features = ["v7"]` | Adapters (`Storage`, `Sync`) | Time-ordered IDs for Solo → Server migration. |
| **Property Testing** | `proptest` | `[dev-dependencies]` | All crates | Randomized invariant fuzzing for `Schedule`, `Billing`, and `Access` rules. |
| **Formal Verification** | `cargo-anneal` | CLI / Lean 4 | `psyapp-core` | Kernel-checked MIR verification with Receipt Schema v3. |
| **Test Runner** | `cargo-nextest` | CLI dev tool | Workspace CI / Agent loop | Fast parallel test execution with low-token failure output. |
| **Static Audit** | `cargo-deny`, `cargo-audit` | CLI dev tools | Workspace CI / Pre-commit | Blocks unmaintained crates, incompatible licenses, and known CVEs in `Cargo.lock`. |

## 3. Document Generation (`Reports` & Receipts)

- Store versioned `.typ` templates inside the repository (e.g., `templates/laudo.typ`, `templates/recibo.typ`).
- Populate template inputs strictly via serialized JSON/dictionary bindings from validated Rust structs; never interpolate raw unescaped user strings into Typst source code.

## 4. Phased Rollout Checklist

- [x] **Phase 1 (Domain & Verification Foundation):** `psyapp-core` isolated with `proptest`, Profile v1 scalar rules, `jiff` at root, and `anneal/` scaffolding.
- [ ] **Phase 2 (Encrypted Storage):** Create `crates/psyapp-storage` with `rusqlite` (`bundled-sqlcipher`), `keyring`, `argon2`, `chacha20poly1305`, and `zeroize`.
- [ ] **Phase 3 (Documents & Supply Chain):** Create `crates/psyapp-docs` with embedded `typst`; add `deny.toml` for `cargo-deny` and `cargo-audit`.
