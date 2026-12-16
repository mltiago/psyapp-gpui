# Stage 01 — Discovery

## Inputs
- `CONTEXT.md` — current state
- `references/architecture.md` — open fundamental decisions

## Skill
`grill-me` — load via `skill_view(name='grill-me')` (or `wayfinder` for broader mapping)

## Transformation
Stress-test and define the fundamental concepts of PsyApp from scratch:
- Core domain entities & boundaries
- Security & persistence model
- Deployment topology
- `gpui-kit` UI structure & shell

## Outputs
- `stages/01-discovery/decisions.md` — resolved architectural decisions

## Check
- Every open decision in `references/architecture.md` has a documented answer in `stages/01-discovery/decisions.md`.
- Human approval before advancing `CONTEXT.md` to `02-architecture`.
