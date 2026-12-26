# AGENTS.md — PsyApp (`psyapp-gpui`)

Native desktop clinical and practice management app for psychologists, built in **Rust** with **`gpui-kit`** (no webview), structured with **ICM (Interpretable Context Methodology)**, and verified with **Google Anneal (`cargo-anneal`)**.

## ICM Layers

```text
Layer 0  AGENTS.md                     — identity, doc map, skill map (this file)
Layer 1  CONTEXT.md                    — active stage, crate map, status, routing
Layer 2  stages/<phase>/CONTEXT.md     — stage contracts (Inputs / Process / Outputs / Check)
Layer 3  references/*.md               — locked bedrock (architecture, stack, Anneal spec)
Layer 4  crates/, src/, stage outputs  — working code, proofs, and run artifacts
```

## Doc Map

| Read when | File |
|-----------|------|
| Checking active stage & crate map | [CONTEXT.md](CONTEXT.md) |
| Executing a stage | `stages/<phase>/CONTEXT.md` |
| Checking locked architecture & security | [references/architecture.md](references/architecture.md) |
| Checking approved crates & guardrails | [references/complementary-stack.md](references/complementary-stack.md) |
| Checking Material Design 3 UI rules | [references/design-system.md](references/design-system.md) |
| Writing or auditing Anneal proofs | [references/anneal-verification.md](references/anneal-verification.md) |
| Running the full agent verification gate | `_tools/verify.sh` |
| Validating workspace links only | `_tools/links.py` |

## Skill Map

| Stage / Task | Skills | When to load |
|--------------|--------|--------------|
| `01-discovery` | `grill-me`, `wayfinder` | Stress-test requirements & map decisions |
| `02-architecture` | `to-spec`, `to-tickets`, `gpui-kit-design-guides` | Lock bedrock in `references/` & define boundaries |
| `03-implementation` | `tdd`, `gpui-kit`, `gpui-kit-design-guides`, `cargo-anneal` | Test-first Rust + `gpui-kit` + formal verification |
| `04-review` | `code-review`, `boundary-audit` | Post-implementation & verification boundary audit |

## Guardrails

- **One home per fact:** Never duplicate architecture, status, or rules across files; link to the canonical file.
- **Keep step context small (< ~8,000 tokens):** Load only the files listed under `## Inputs` in the active stage's `CONTEXT.md`.
- **Anneal MIR isolation:** Keep `crates/psyapp-core` free of normal/build dependencies, async runtimes, FFI, and UI crates.
- **No error/lint suppression:** Never add `#[allow(...)]`, `#![allow(...)]`, `#[ignore]`, `sorry`, `admit`, `axiom`, `implemented_by`/`extern`, or weaken specs/checks to hide bugs. Fix the root cause or report the failure honestly.

## Walk Test

Any agent with no prior memory must be able to:
1. Read `AGENTS.md` → [CONTEXT.md](CONTEXT.md)
2. Open the active stage contract in `stages/<phase>/CONTEXT.md`
3. Load only its declared `Inputs` and named skills
4. Run `bash _tools/verify.sh` (which runs `python3 -I _tools/links.py`, tests, clippy, and Anneal when available)
