# CONTEXT.md — PsyApp (`psyapp-gpui`)

## Current State

- **Active Stage:** `03-implementation`
- **Completed Stages:**
  - `01-discovery` — resolved decisions in [stages/01-discovery/decisions.md](stages/01-discovery/decisions.md)
  - `02-architecture` — locked bedrock in [references/architecture.md](references/architecture.md)
- **Next Action:** Execute [stages/03-implementation/CONTEXT.md](stages/03-implementation/CONTEXT.md) test-first (`psyapp-core` domain + Anneal specs → adapters → `gpui-kit` views).

## Workspace Layout

| Path | Role | Verification |
|------|------|--------------|
| `crates/psyapp-core` | Pure, dependency-free domain kernel (`money`, `schedule`, `access`) | `cargo test -p psyapp-core`, `proptest`, `cargo anneal verify` |
| `crates/psyapp-core/anneal/` | Google Anneal request & Lean 4 `Spec`/`Proof` modules | `cargo anneal verify --request crates/psyapp-core/anneal/request.json` |
| `crates/psyapp-storage` | Zero-Knowledge Tier 2 crypto (`Argon2id` + `ChaCha20-Poly1305`) & `PracticeStore` | `cargo test -p psyapp-storage`, `clippy -D warnings` |
| `src/` | `gpui-kit` desktop application shell (6 core modules) | `cargo check`, `#[gpui_kit::test]` |
| `references/` | Layer 3 locked architecture, stack guardrails, Anneal spec | Validated by `_tools/links.py` |
| `stages/` | Layer 2 stage contracts (`01-discovery` .. `04-review`) | Validated by `_tools/links.py` |
| `_tools/` | Deterministic workspace checks (`links.py`, `verify.sh`) | `bash _tools/verify.sh` |

## Routing

| Task | Load |
|------|------|
| Implement next feature / domain rule | [stages/03-implementation/CONTEXT.md](stages/03-implementation/CONTEXT.md) |
| Check locked architecture & security | [references/architecture.md](references/architecture.md) |
| Check approved crates & compliance | [references/complementary-stack.md](references/complementary-stack.md) |
| Write or audit Anneal specs/proofs | [references/anneal-verification.md](references/anneal-verification.md) |
| Run post-implementation review | [stages/04-review/CONTEXT.md](stages/04-review/CONTEXT.md) |
| Verify workspace integrity & code | `bash _tools/verify.sh` |
