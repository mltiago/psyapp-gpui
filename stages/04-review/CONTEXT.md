# 04-review — Architecture, Security & Verification Audit

One job: audit implementation and Anneal verification receipts against Layer 3 invariants before sign-off.

## Inputs
- Working (this run): `stages/03-implementation/check.md`
- Reference (every run): `references/architecture.md`
- Reference (every run): `references/complementary-stack.md`
- Reference (every run): `references/anneal-verification.md`

Do NOT load: `stages/01-discovery/`, `_archive/`, or raw build logs outside `target/anneal/`.

## Skills
- `code-review`
- `boundary-audit` (for Anneal specification & Receipt v3 auditing)

## Process
1. Verify `stages/03-implementation/check.md` begins with `pass`.
2. Audit `crates/psyapp-core` for Anneal Profile v1 compliance (zero normal deps, no `unsafe` without explicit `Specs.safety`, no weakened specs).
3. If `target/anneal/psyapp-core-receipt.json` exists, inspect Receipt v3 `verdict`, `assumptions`, `excluded_items`, and `elaboration_sandbox`.
4. Audit Zero-Knowledge boundaries (Tier 1 vs Tier 2 separation, no client PII in Google Calendar payloads, no WebView deps).
5. Write findings and sign-off status to `stages/04-review/REVIEW.md`.

## Outputs
- `stages/04-review/REVIEW.md`

## Check
Zero unresolved critical/high findings in `stages/04-review/REVIEW.md`, `bash _tools/verify.sh` exits `0`, and human sign-off recorded.
