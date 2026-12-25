# 01-discovery — Resolve Fundamental Decisions

One job: stress-test requirements and record locked product/architecture decisions before design.

## Inputs
- Reference (every run): `CONTEXT.md`
- Reference (every run): `references/architecture.md`

Do NOT load: `src/`, `crates/`, other stages' contracts, or `_archive/`.

## Skills
- `grill-me` (or `wayfinder` for broader decision mapping)

## Process
1. Identify unresolved domain, security, deployment, and UI scope questions.
2. Stress-test each decision with the human owner until unambiguous.
3. Write resolved decisions to `stages/01-discovery/decisions.md`.

## Outputs
- `stages/01-discovery/decisions.md`

## Check
Human confirms every open architectural/domain decision has an explicit answer in `stages/01-discovery/decisions.md` before advancing `CONTEXT.md` to `02-architecture`.
