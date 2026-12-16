# Stage 02 — Architecture & Spec

## Inputs
- `stages/01-discovery/decisions.md` — approved discovery decisions

## Skill
`to-spec` — load via `skill_view(name='to-spec')`
`gpui-kit-design-guides` — load via `skill_view(name='gpui-kit-design-guides')` (for UI/layout spec)

## Transformation
Lock the bedrock in `references/architecture.md`, create `references/domain.md` and `references/security.md` if needed, and scaffold the Rust/Cargo workspace with `gpui-kit`.

## Outputs
- Updated `references/architecture.md` (locked)
- `Cargo.toml` + minimal `gpui-kit` hello-world binary

## Check
- `cargo check` passes.
- `python3 -I _tools/links.py` passes.
