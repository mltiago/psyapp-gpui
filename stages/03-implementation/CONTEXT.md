# Stage 03 — Implementation

## Inputs
- `references/architecture.md` — locked bedrock
- `stages/02-architecture/` — spec & Cargo workspace

## Skill
`tdd` — load via `skill_view(name='tdd')`
`gpui-kit` — load via `skill_view(name='gpui-kit')`
`gpui-kit-design-guides` — load via `skill_view(name='gpui-kit-design-guides')`

## Transformation
Implement features test-first (red-green-refactor) within the locked architecture.

## Outputs
- `src/` — Rust + `gpui-kit` implementation
- `stages/03-implementation/TESTS.md` — test report

## Check
- `cargo test` passes with zero warnings/failures.
