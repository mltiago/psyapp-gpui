# Anneal Formal Verification Guide (`cargo-anneal`)

> Layer 3 bedrock for formally verifying `crates/psyapp-core` with **Google Anneal** (`google/anneal`, Lean 4 MIR verifier).

## 1. Purpose

Google Anneal translates `rustc` MIR into Lean 4 and kernel-checks that Rust code is free of undefined behavior / unintended panics and conforms to developer-authored Lean 4 specifications, producing an auditable **Receipt Schema v3** JSON file.

In `psyapp-gpui`, Anneal verifies **high-assurance pure domain invariants** in `crates/psyapp-core`:
- **Billing arithmetic (`money`):** overflow-safe cent addition/subtraction, round-trip and non-negative billing invariants.
- **Scheduling (`schedule`):** valid half-open interval construction `[start, end)`, overlap symmetry, and adjacent non-overlap.
- **Zero-Knowledge Access Control (`access`):** Tier 2 clinical payloads (`Records`, `Reports`) are provably inaccessible to non-clinician roles (e.g., `Reception`).

## 2. Profile v1 Coding Rules for `psyapp-core`

Anneal's default **Profile v1** (the profile backed by universal `lean-miri` refinement proofs) verifies a **pointer-free scalar subset of Rust**. To keep `psyapp-core` verifiable under Profile v1:

1. **Zero Normal or Build Dependencies:** `crates/psyapp-core/Cargo.toml` must keep `[dependencies]` empty (`[dev-dependencies]` like `proptest` are ignored by Anneal).
2. **Pass Scalars / `Copy` Types by Value:** Avoid `&self` / `&T` references in Anneal-verified functions (references trigger experimental Profile v2). Prefer `Copy` structs or pure scalar free functions (`i64`, `u8`, `bool`).
3. **Avoid Closures and Combinators in Verified Kernels:** Use explicit `match` / `if` instead of `Option::map(...)` or iterator chains so captured MIR stays minimal and direct.
4. **No `unsafe` by Default:** Keep `#![forbid(unsafe_code)]` on `psyapp-core`. If a future low-level primitive requires `unsafe`, isolate it in a dedicated module with explicit `Specs.safety` caller preconditions (never `False`).
5. **Trait Exclusions for Whole-Crate Runs:** When running `CrateTheorem`, exclude unreachable formatting impls via `--exclude-trait core::fmt::Debug` (allowlisted by Anneal and disclosed in Receipt v3 `excluded_items`).

## 3. Repository Layout for Anneal

```text
crates/psyapp-core/
├── Cargo.toml                 # Zero [dependencies]; proptest in [dev-dependencies]
├── src/
│   ├── lib.rs                 # #![forbid(unsafe_code)], module exports
│   ├── money.rs               # Pure scalar cent arithmetic
│   ├── schedule.rs            # Pure scalar interval & overlap math
│   └── access.rs              # Pure scalar RBAC / Zero-Knowledge tier policy
└── anneal/
    ├── request.json           # Anneal Schema v1 request (selected_unit / crate)
    └── proof/
        ├── Spec.lean          # Lean 4 specification (Trusted.MirSemantics)
        └── Proof.lean         # Lean 4 proof (Expected.claim)
```

## 4. Verification Ladder & Commands

Agents run checks in ascending cost order:

```sh
# 1. Fast unit + property tests (every edit)
cargo test -p psyapp-core

# 2. Static lints (every edit)
cargo clippy -p psyapp-core --all-targets -- -D warnings

# 3. Formal verification via Anneal (when cargo-anneal is installed)
cargo anneal verify \
  --request crates/psyapp-core/anneal/request.json \
  --receipt-out target/anneal/psyapp-core-receipt.json
```

> Note: Keep `--receipt-out` under `target/anneal/` (never inside the Anneal `.olean` cache or source/proof directories).

## 5. Agent Rules for Diagnosing Anneal Failures

- **Trust Exit Codes + Receipt v3:** `0` verified, `1` verification failure, `2` operational/argument error, `3` `--fast-check` without kernel replay.
- **Check `verdict` Honesty:** Only `[OK]` is an untainted whole-crate pass; `[SCOPED]` indicates `selected_unit`; `[WARN]` / `[TAINTED]` must be surfaced verbatim in review notes.
- **Step 0 — Rust Bug Triage First:** On `proof_failed`, first inspect `reason` (`heartbeat_limit_exceeded` / `recursion_depth_exceeded` are Lean resource limits, not spec rejections). Otherwise compare `generated/Expected.lean` and `capture/Captured.lean` against the Rust code for real bugs (missing overflow guard, off-by-one, panic path).
- **Never Weaken Specs Silently:** Never relax `Specs.safety` or `Specs.property` just to make a proof pass. Escalate any code-vs-spec mismatch to the human reviewer.
- **Keep Lean Imports Tight:** Use `module` + `prelude` + targeted `Init.*` imports; never use monolithic `import Init` (fails closed in pinned `verify`).
