---
document_type: architectural-reference
target_project: psyapp-gpui
icm_layer: Layer 3 (references/complementary-stack.md)
agent_runtime: Hermes Agent
status: proposed-dependencies
compliance_scope: LGPD, CFP (Conselho Federal de Psicologia)
---

# AGENT DIRECTIVE: Complementary Stack & Guardrails for `psyapp-gpui`

## 1. Purpose & Architectural Constraints
This specification defines approved Rust crates and verification tools to complement **ICM (`icm-architect`)**, **`gpui-kit`**, and **Google Anneal (`cargo-anneal`)** in `psyapp-gpui`.

### Mandatory Invariants (DO NOT VIOLATE)
1. **Zero WebView / Browser Runtimes:** Never introduce `webview`, `wry`, `tauri`, `cef`, or headless browser dependencies for UI or PDF rendering.
2. **Anneal MIR Isolation:** Keep `psyapp-core` (the domain crate verified by `cargo anneal verify`) 100% free of async runtimes, FFI bindings (`rusqlite`, `keyring`), and UI dependencies (`gpui-kit`). All storage, crypto, and PDF libraries listed below MUST live in separate adapter crates or modules (`psyapp-storage`, `psyapp-docs`, or `psyapp-ui`).
3. **Scalar-Friendly Domain Types:** Represent timestamps as integer epochs (`i64`) at the `psyapp-core` boundary, converting to/from `jiff` types only in adapter/UI layers. Represent monetary amounts (`Financeiro`) exclusively as integer cents (`i64` / `u64`).

---

## 2. Approved Crate Matrix

| Domain | Crate / Tool | Feature Flags / Config | Target Module(s) | Architectural Role |
| :--- | :--- | :--- | :--- | :--- |
| **Encrypted DB** | `rusqlite` | `features = ["bundled-sqlcipher"]` | `psyapp-storage` | Local-first SQLite persistence with transparent 256-bit AES encryption at rest. |
| **Sync Engine** | `libsql` | Optional / Phase 3 | `psyapp-storage` | Embedded SQLite-compatible engine enabling optional multi-clinician replication. |
| **Envelope Crypto** | `argon2`, `chacha20poly1305` | Pure Rust implementations | `psyapp-storage` (`Prontuário`) | Per-clinician passphrase key derivation and AEAD encryption of clinical note blobs. |
| **OS Key Vault** | `keyring` (`keyring-rs`) | Native OS backends | `psyapp-storage` (`Configurações`) | Stores DB master key and credentials in OS keyring (Secret Service, Keychain, WinCred). |
| **PDF Generation** | `typst` | Embedded library crate | `psyapp-docs` (`Laudos`, `Financeiro`) | Compiles Typst markup templates to print-ready PDFs in-process without external binaries. |
| **Date & Time** | `jiff` | Default features | `psyapp-core` adapters (`Agenda`) | Timezone-aware recurring session math and DST-safe scheduling conversions. |
| **Property Testing** | `proptest` | `[dev-dependencies]` | All crates | Randomized invariant fuzzing for `Agenda` overlaps, `Financeiro` splits, and RBAC rules. |
| **Test Runner** | `cargo-nextest` | CLI dev tool | Workspace CI / Agent loop | Fast parallel test execution with low-token failure output for agent context efficiency. |
| **Static Audit** | `cargo-deny`, `cargo-audit` | CLI dev tools | Workspace CI / Pre-commit | Blocks unmaintained crates, incompatible licenses, and known CVEs in `Cargo.lock`. |

---

## 3. Security & Privacy Specifications

### 3.1 Two-Tier Encryption Model (`Prontuário` & `Laudos`)
* **Tier 1 (Database-Level):** Encrypt the entire SQLite database file via `SQLCipher`. Retrieve the database encryption key via `keyring-rs` at startup; never write raw keys to plaintext config files or logs.
* **Tier 2 (Record-Level Envelope Encryption):**
  * Derive a Clinician Master Key (CMK) from the psychologist's personal passphrase using `argon2` (`Argon2id`).
  * Encrypt sensitive clinical note payloads (`Prontuário` entries and draft `Laudos`) with `chacha20poly1305` before persisting to SQLite.
  * **Access Rule:** Reception/administrative roles may query `Agenda` and `Financeiro` metadata via Tier 1 access, but MUST NOT possess keys to decrypt Tier 2 clinical blobs.

### 3.2 Document Generation (`Laudos` & Receipts)
* Store versioned `.typ` templates inside the repository (e.g., `templates/laudo.typ`, `templates/recibo.typ`).
* Populate template inputs strictly via serialized JSON/dictionary bindings from validated Rust structs; never interpolate raw unescaped user strings into Typst source code.

---

## 4. Agent Execution & Verification Protocol (`03-implementation`)

When implementing features using these tools, execute the following sequence:

1. **Define Domain Rules First (`psyapp-core`):**
   * Write pure Rust functions for state transitions, RBAC checks, `Agenda` conflict detection, and `Financeiro` cent arithmetic.
   * Verify with `cargo anneal verify` (where supported by Profile v1) and `proptest` suites.
2. **Implement Adapter Layer (`psyapp-storage` / `psyapp-docs`):**
   * Implement `rusqlite` repositories, `chacha20poly1305` encryption wrappers, `jiff` schedule expanders, and `typst` PDF compilers.
   * Write integration tests using temporary in-memory or ephemeral encrypted SQLite databases.
3. **Wire UI (`psyapp-ui` / `gpui-kit`):**
   * Connect views (`Agenda`, `Clients`, `Prontuário`, `Laudos`, `Financeiro`, `Configurações`) to adapter commands.
   * Verify UI state and focus flows with `#[gpui_kit::test]`.
4. **Run Verification Gate Before Commit:**
   ```bash
   cargo nextest run
   cargo clippy --workspace --all-targets -- -D warnings
   cargo deny check
   ```

---

## 5. Phased Rollout Checklist

- [ ] **Phase 1 (Domain & Testing):** Add `proptest` and `jiff`; configure `cargo-nextest` in agent workflow.
- [ ] **Phase 2 (Encrypted Storage):** Create `psyapp-storage` crate with `rusqlite` (`bundled-sqlcipher`), `keyring`, `argon2`, and `chacha20poly1305`.
- [ ] **Phase 3 (Documents & Supply Chain):** Create `psyapp-docs` crate with embedded `typst`; add `deny.toml` for `cargo-deny` and `cargo-audit`.
