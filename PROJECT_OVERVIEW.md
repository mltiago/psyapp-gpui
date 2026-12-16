# PsyApp (gpui-kit) — Project Structure & Current Status

**PsyApp** is a native desktop clinical and practice management application for psychologists, rebuilt from scratch in **Rust** using **`gpui-kit`** (GPUI, no webview) and structured with **ICM (Interpretable Context Methodology)**.

---

## 1. Current Status

- **Active Stage:** `03-implementation` (Test-Driven Development)
- **Completed Stages:**
  - `01-discovery`: Requirements and key architectural/domain decisions recorded in `stages/01-discovery/decisions.md`.
  - `02-architecture`: Core stack, security model, deployment topology, and v1 domain scope locked in `references/architecture.md`. `Cargo.toml` initialized with `gpui-kit = "0.12"` and `cargo check` passes.
- **Current Code (`src/main.rs`):**
  - Initial `gpui-kit` application shell with sidebar navigation for the 6 core sections:
    - **Agenda** (scheduling, recurrence, generic Google Calendar sync)
    - **Clients** (canonical term `Client`, emergency contacts, history)
    - **Prontuário** (session evolution & encrypted clinical notes)
    - **Laudos** (immutable reports & AES-256-GCM encrypted attachments)
    - **Financeiro** (per-session or package payment tracking)
    - **Configurações** (Solo/Server mode, language, regional profile e.g. CFP, keys)
- **Next Step:** Implement domain, persistence, zero-knowledge crypto, and UI features test-first (`cargo test`) under `stages/03-implementation/CONTEXT.md`.

---

## 2. Project Structure (ICM Layers)

```text
psyapp-gpui/
├── AGENTS.md                  # Layer 0: Project identity, doc map, skill map, walk test
├── CONTEXT.md                 # Layer 1: Active stage, status, task routing
├── Cargo.toml                 # Rust manifest (currently gpui-kit = "0.12")
├── Cargo.lock
├── references/                # Layer 3: Locked architectural bedrock
│   └── architecture.md        # Core stack, topology, ZK security, domain scope, modularity
├── stages/                    # Layer 2: Phase contracts & stage artifacts
│   ├── 01-discovery/
│   │   ├── CONTEXT.md
│   │   └── decisions.md
│   ├── 02-architecture/
│   │   └── CONTEXT.md
│   ├── 03-implementation/
│   │   └── CONTEXT.md
│   └── 04-review/
│       └── CONTEXT.md
├── src/                       # Layer 4: Working Rust + gpui-kit source code
│   └── main.rs                # Initial navigation shell (194 lines)
├── _tools/
│   └── links.py               # ICM workspace link validator
├── .agents/                   # Local agent skills (gpui-kit, gpui-kit-design-guides)
└── skills-lock.json
```

---

## 3. Locked Architecture (`references/architecture.md`)

### Core Stack
- **UI:** `gpui-kit` (Rust + GPUI, native desktop, no webview).
- **Persistence & Zero-Knowledge:**
  - `rusqlite` (`bundled-sqlcipher`) — encrypted local SQLite.
  - `argon2` — master key derivation.
  - `aes-gcm` — attachment & sync envelope encryption.
  - `zeroize` — memory zeroization for keys/secrets.
- **Domain, Scheduling & Finance:** `uuid` (v7), `chrono`, `rust_decimal`, `serde` + `serde_json` / `toml`.
- **Network & Integrations:** `reqwest` + `tokio`, `oauth2` (PKCE for Google Calendar).
- **Supply-Chain:** `cargo-audit`, `cargo-deny`.

### Deployment Topology
- **Solo Mode (Single Device):** 100% offline/local with full encrypted DB.
- **Server Mode (Client-Server):** Central server + desktop `gpui-kit` clients with offline/sync.
- **Boundary:** UI (`gpui-kit`) communicates only with a unified repository/service trait, never directly with SQLite or HTTP.

### Security Model (Unified Zero-Knowledge)
- Client derives the master key (`argon2`) and encrypts clinical data locally (`SQLCipher` + `AES-256-GCM`).
- In Client-Server mode, the server is blind to clinical text (stores only encrypted envelopes + minimal structural metadata for scheduling/billing).
- **Google Calendar:** Receives only time slots and a generic/customizable title (e.g. `"Atendimento"`), never `Client` identity or clinical data.

### Domain Scope (v1)
- **Canonical Term:** `Client` (UI label configurable in Preferences).
- **In Scope:** `Clients`, `Agenda`, `Prontuário / Evolução`, `Laudos / Anexos` (immutable), `Financeiro`.
- **Out of Scope (v1):** Telehealth, Patient Portal.
- **Modularity:** No dynamic executable plugins; declarative regional/professional rules (CFP, currency, language, retention) and editable Markdown/structured clinical templates; mandatory language selection on first start.
