# CONTEXT.md — PsyApp (`psyapp-gpui`)

## Current State

- **Active Stage:** `04-review` (foundation audit complete; visual polish & live integrations next)
- **Completed Stages:**
  - `01-discovery` — resolved decisions in [stages/01-discovery/decisions.md](stages/01-discovery/decisions.md)
  - `02-architecture` — locked bedrock in [references/architecture.md](references/architecture.md)
  - `03-implementation` — core, storage, docs, i18n, and `gpui-kit` prototype in [stages/03-implementation/check.md](stages/03-implementation/check.md)
- **Next Action:** Run [stages/04-review/CONTEXT.md](stages/04-review/CONTEXT.md) findings & polish items in [stages/04-review/REVIEW.md](stages/04-review/REVIEW.md).

## Workspace Layout

| Path | Role | Verification |
|------|------|--------------|
| `crates/psyapp-core` | Pure, dependency-free domain kernel (`access`, `money`, `profile`, `schedule`) | `cargo test -p psyapp-core`, `proptest`, `cargo anneal verify` |
| `crates/psyapp-core/anneal/` | Google Anneal request & Lean 4 `Spec`/`Proof` modules | `cargo anneal verify --request crates/psyapp-core/anneal/request.json` |
| `crates/psyapp-storage` | Zero-Knowledge `SQLCipher` + `Argon2id` + `ChaCha20-Poly1305` + `backup` + `vault` + `audit` + `calendar` | `cargo test -p psyapp-storage`, `clippy -D warnings` |
| `crates/psyapp-docs` | Embedded versioned `.typ` templates with strict JSON escaping (zero WebView) | `cargo test -p psyapp-docs`, `clippy -D warnings` |
| `src/` | `gpui-kit` desktop app shell (6 modules + Lock Screen) & compiled-in `i18n.rs` | `cargo check`, `#[gpui_kit::test]` |
| `references/` | Layer 3 locked architecture, stack guardrails, Anneal spec, M3 design system | Validated by `_tools/links.py` |
| `stages/` | Layer 2 stage contracts (`01-discovery` .. `04-review`) | Validated by `_tools/links.py` |
| `_tools/` | Deterministic workspace checks (`links.py`, `verify.sh`) | `bash _tools/verify.sh` |

## Routing

| Task | Load |
|------|------|
| Review current audit & open items | [stages/04-review/REVIEW.md](stages/04-review/REVIEW.md) |
| Implement next feature / domain rule | [stages/03-implementation/CONTEXT.md](stages/03-implementation/CONTEXT.md) |
| Check locked architecture & security | [references/architecture.md](references/architecture.md) |
| Check approved crates & compliance | [references/complementary-stack.md](references/complementary-stack.md) |
| Check Material Design 3 UI rules | [references/design-system.md](references/design-system.md) |
| Write or audit Anneal specs/proofs | [references/anneal-verification.md](references/anneal-verification.md) |
| Verify workspace integrity & code | `bash _tools/verify.sh` |
