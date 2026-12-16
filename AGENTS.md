# AGENTS.md — PsyApp (gpui-kit)

PsyApp rebuilt from zero with **gpui-kit** (Rust + GPUI) and **ICM** (Interpretable Context Methodology).

## ICM Layers

```
Layer 0  this file (AGENTS.md)          — identity, doc map, skill map
Layer 1  CONTEXT.md                     — current stage, status, task routing
Layer 2  stages/<phase>/CONTEXT.md      — phase contracts (inputs / skill / outputs / check)
Layer 3  references/*.md                — bedrock (architecture, domain, security — locked per stage)
Layer 4  src/ & stage artifacts         — working code and outputs
```

## Doc Map

| Read when | File |
|-----------|------|
| Entering the repo | `AGENTS.md` |
| Checking current stage & routing | `CONTEXT.md` |
| Executing a stage | `stages/<phase>/CONTEXT.md` |
| Checking locked architecture | `references/architecture.md` |
| Validating workspace links | `_tools/links.py` |

## Skill Map

| Stage | Skill | When to load |
|-------|-------|--------------|
| `01-discovery` | `grill-me`, `wayfinder` | Stress-test requirements & map decisions |
| `02-architecture` | `to-spec`, `to-tickets`, `gpui-kit-design-guides` | Lock bedrock in `references/` & break into tickets |
| `03-implementation` | `tdd`, `gpui-kit`, `gpui-kit-design-guides` | Test-first implementation in Rust + `gpui-kit` |
| `04-review` | `code-review` | Post-implementation review |

## Walk Test

Any agent with no prior memory must be able to:
1. Read `AGENTS.md` → `CONTEXT.md`
2. Identify the active stage and its `stages/<phase>/CONTEXT.md`
3. Load the named skill and execute within constraints
4. Run `python3 -I _tools/links.py` to verify workspace integrity
