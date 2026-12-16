# Stage 04 — Review

## Inputs
- `stages/03-implementation/TESTS.md` — passing test report
- `references/architecture.md` — locked bedrock

## Skill
`code-review` — load via `skill_view(name='code-review')`

## Transformation
Review implementation against `references/architecture.md` constraints, security model, and code quality.

## Outputs
- `stages/04-review/REVIEW.md` — review findings & sign-off

## Check
- No unresolved critical/high findings; human sign-off.
