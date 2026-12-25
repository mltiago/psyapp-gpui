# 02-architecture — Lock Bedrock & Workspace Boundaries

One job: turn discovery decisions into locked Layer 3 references and a compiling Rust/Cargo workspace.

## Inputs
- Working (this run): `stages/01-discovery/decisions.md`
- Reference (every run): `references/architecture.md`
- Reference (every run): `references/complementary-stack.md`
- Reference (every run): `references/anneal-verification.md`

Do NOT load: `_archive/`, `stages/03-implementation/`, or `stages/04-review/`.

## Skills
- `to-spec`
- `to-tickets`
- `gpui-kit-design-guides`

## Process
1. Lock crate boundaries, zero-knowledge security model, and approved crates in `references/architecture.md` and `references/complementary-stack.md`.
2. Lock Anneal Profile v1 isolation rules in `references/anneal-verification.md`.
3. Scaffold or update `Cargo.toml`, `crates/psyapp-core`, and the minimal `gpui-kit` shell in `src/main.rs`.
4. Run `bash _tools/verify.sh` from the workspace root.

## Outputs
- `references/architecture.md` (locked)
- `references/complementary-stack.md` (locked)
- `references/anneal-verification.md` (locked)
- `Cargo.toml`, `crates/psyapp-core/`, `src/main.rs`

## Check
`bash _tools/verify.sh` exits `0` (`python3 -I _tools/links.py`, `cargo test -p psyapp-core`, and `cargo clippy -p psyapp-core` all pass) and human approves locking Layer 3.
