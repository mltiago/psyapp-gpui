# PsyApp (`psyapp-gpui`)

A native desktop clinical and practice management application for psychologists, built in **Rust** with **`gpui-kit`** (GPUI, no webview), structured with **ICM (Interpretable Context Methodology)**, and designed for formal verification with **Google Anneal (`cargo-anneal`)**.

## Start Here

This repository follows **one home per fact** — status, architecture, and stage contracts live in their canonical ICM files:

- **Agent Entry Point (Layer 0):** [AGENTS.md](AGENTS.md)
- **Active Stage & Workspace Map (Layer 1):** [CONTEXT.md](CONTEXT.md)
- **Locked Architecture (Layer 3):** [references/architecture.md](references/architecture.md)
- **Anneal Verification Guide (Layer 3):** [references/anneal-verification.md](references/anneal-verification.md)

## Quick Verification

```sh
bash _tools/verify.sh
```

Runs ICM link integrity (`_tools/links.py`), `psyapp-core` unit/property tests, `clippy`, and `cargo anneal verify` (when `cargo-anneal` is installed).
