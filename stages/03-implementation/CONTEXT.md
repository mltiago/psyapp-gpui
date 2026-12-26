# 03-implementation — Test-First & Formally Verified Implementation

One job: implement PsyApp features test-first (`psyapp-core` → adapters → `gpui-kit` UI) within the locked Layer 3 invariants.

## Inputs
- Reference (every run): `references/architecture.md`
- Reference (every run): `references/complementary-stack.md`
- Reference (every run): `references/design-system.md`
- Reference (every run): `references/anneal-verification.md`
- Working (this run): `crates/psyapp-core/src/lib.rs`
- Working (this run): `src/main.rs`

Do NOT load: `stages/01-discovery/`, `stages/04-review/`, `_archive/`, or unrelated modules outside the active slice.

## Skills
- `tdd`
- `gpui-kit`
- `gpui-kit-design-guides`
- `cargo-anneal` (when authoring/checking Lean 4 specs and proofs for `psyapp-core`)

## Process
1. **Pure Domain First (`crates/psyapp-core`):** Write scalar, dependency-free domain functions and `proptest` invariants following `references/anneal-verification.md` (Profile v1 rules).
2. **Formal Spec & Proof (`crates/psyapp-core/anneal/`):** Update `request.json`, `proof/Spec.lean`, and `proof/Proof.lean` for any new verified kernel function. Never weaken `Specs.safety` or `Specs.property` to force a proof through.
3. **Adapters & UI (`crates/psyapp-storage`, `crates/psyapp-docs`, `src/`):** Wire I/O, encryption, `jiff` conversions, and `gpui-kit` views behind repository/service traits.
4. **Verification Gate:** Run `bash _tools/verify.sh` from the workspace root and record the run summary in `stages/03-implementation/check.md` (first line `pass` or `fail: <why>`).

## Outputs
- `crates/psyapp-core/` (Rust + `proptest` + `anneal/` specs/proofs)
- `src/` (`gpui-kit` UI implementation)
- `stages/03-implementation/check.md` (verification verdict)

## Check
`bash _tools/verify.sh` exits `0` (`_tools/links.py`, `cargo test`, `cargo clippy -- -D warnings`, and `cargo anneal verify` when installed) and `stages/03-implementation/check.md` starts with `pass`.
