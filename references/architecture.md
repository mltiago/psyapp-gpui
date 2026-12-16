# Architecture — PsyApp (gpui-kit)

> Status: **Locked (`02-architecture`)**. Decisions from `stages/01-discovery/decisions.md`.

## 1. Core Stack

- **UI:** `gpui-kit` (Rust + GPUI, native desktop, no webview).
- **Persistence & Zero-Knowledge:**
  - `rusqlite` (`bundled-sqlcipher`) — encrypted local SQLite.
  - `argon2` — master key derivation.
  - `aes-gcm` — attachment & sync envelope encryption.
  - `zeroize` — memory zeroization for keys/secrets.
- **Domain, Scheduling & Finance:**
  - `uuid` (v7) — time-ordered IDs for Solo → Server migration.
  - `chrono` — scheduling, recurrence, timezones.
  - `rust_decimal` — exact financial arithmetic.
  - `serde` + `serde_json` / `toml` — declarative profiles & sync payloads.
- **Network & Integrations:**
  - `reqwest` + `tokio` — HTTP/TLS client (Server mode & Google Calendar API).
  - `oauth2` — OAuth2 PKCE for Google Calendar.
- **Supply-Chain:** `cargo-audit`, `cargo-deny`.

## 2. Deployment Topology

- **Modo Solo (Dispositivo único):** 100% offline/local, full encrypted DB.
- **Modo com Servidor (Client-server):** central server + desktop `gpui-kit` clients with offline/sync.
- **Boundary:** UI (`gpui-kit`) talks only to a unified repository/service trait, never directly to SQLite or HTTP.

## 3. Security Model (Unified Zero-Knowledge)

- Client derives master key (`argon2`) and encrypts clinical data locally (`SQLCipher` + `AES-256-GCM`).
- Server (in Client-server mode) is blind to clinical text: stores only encrypted envelopes + minimal structural metadata (scheduling/billing).
- **Google Calendar:** receives only time slot + generic/customizable title (e.g. `"Atendimento"`), never `Client` identity or clinical data.

## 4. Domain Scope (v1)

- Canonical term: `Client` (UI label configurable in Preferences).
- Modules: `Clients`, `Agenda` (Google Calendar compatible), `Prontuário / Evolução`, `Laudos / Anexos` (immutable), `Financeiro`.
- Out of scope (v1): Telehealth, Patient Portal.

## 5. Modularity

- **No dynamic executable plugins** (avoids arbitrary code execution vector).
- **Declarative regional/professional rules** (CFP, currency, language, retention) as validated data/config.
- **Clinical templates** in editable Markdown/structured text.
- **Mandatory language selection** on first start.
