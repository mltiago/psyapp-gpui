# PsyApp (`psyapp-gpui`)

A native desktop clinical and practice management application for psychologists, built in **Rust** with **`gpui-kit`** (GPUI, no webview) and structured with **ICM (Interpretable Context Methodology)**.

## For AI Agents & Reviewers

Start here to understand the repository structure, locked architecture, and current implementation state:

- **Project Overview & Current Status:** [`PROJECT_OVERVIEW.md`](./PROJECT_OVERVIEW.md)
- **ICM Entry Point (Layer 0):** [`AGENTS.md`](./AGENTS.md)
- **Active Stage & Routing (Layer 1):** [`CONTEXT.md`](./CONTEXT.md)
- **Locked Architecture (Layer 3):** [`references/architecture.md`](./references/architecture.md)
- **Current Stage Contract (`03-implementation`):** [`stages/03-implementation/CONTEXT.md`](./stages/03-implementation/CONTEXT.md)

### Current State
- **Stage:** `03-implementation` (TDD)
- **Completed:** `01-discovery` and `02-architecture` (`references/architecture.md` locked, `cargo check` passes)
- **Code:** Initial `gpui-kit` navigation shell in `src/main.rs` covering `Agenda`, `Clients`, `Prontuário`, `Laudos`, `Financeiro`, and `Configurações`.
