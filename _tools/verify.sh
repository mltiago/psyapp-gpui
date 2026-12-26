#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

REQUIRE_ANNEAL=0
ALLOW_UNSANDBOXED=0
for arg in "$@"; do
  case "$arg" in
    --require-anneal) REQUIRE_ANNEAL=1 ;;
    --allow-unsandboxed-elaboration) ALLOW_UNSANDBOXED=1 ;;
    *)
      echo "Unknown option: $arg"
      echo "Usage: bash _tools/verify.sh [--require-anneal] [--allow-unsandboxed-elaboration]"
      exit 2
      ;;
  esac
done

echo "==> [1/5] ICM workspace link & input contract check"
python3 -I _tools/links.py

echo "==> [2/5] Architectural, Anneal Profile v1 & anti-bypass guardrail check"
python3 -I - <<'PY'
import json
import re
import sys
import tomllib
from pathlib import Path

root = Path.cwd()
failures = []

# 1. Anneal MIR isolation: zero normal/build dependencies in psyapp-core.
core_toml = tomllib.loads((root / "crates/psyapp-core/Cargo.toml").read_text(encoding="utf-8"))
normal_deps = core_toml.get("dependencies", {})
build_deps = core_toml.get("build-dependencies", {})
if normal_deps or build_deps:
    failures.append(f"psyapp-core must have zero normal/build dependencies (found: {normal_deps}, {build_deps})")

# 2. #![forbid(unsafe_code)] must remain present in psyapp-core, psyapp-storage, and psyapp-docs.
for crate_lib in [
    "crates/psyapp-core/src/lib.rs",
    "crates/psyapp-storage/src/lib.rs",
    "crates/psyapp-docs/src/lib.rs",
]:
    text = (root / crate_lib).read_text(encoding="utf-8")
    if "#![forbid(unsafe_code)]" not in text:
        failures.append(f"{crate_lib} must declare #![forbid(unsafe_code)]")

# 3. Zero WebView / browser runtime dependencies across all workspace manifests.
forbidden_crates = {"webview", "wry", "tauri", "cef", "webkit2gtk"}
for manifest in [
    root / "Cargo.toml",
    root / "crates/psyapp-core/Cargo.toml",
    root / "crates/psyapp-storage/Cargo.toml",
    root / "crates/psyapp-docs/Cargo.toml",
]:
    data = tomllib.loads(manifest.read_text(encoding="utf-8"))
    deps = set(data.get("dependencies", {}).keys()) | set(data.get("build-dependencies", {}).keys())
    hits = sorted(deps & forbidden_crates)
    if hits:
        failures.append(f"forbidden WebView dependency in {manifest.relative_to(root)}: {hits}")

# 4. Anti-suppression scan in Rust sources (no silencing warnings, clippy, or skipping tests).
rust_bans = [
    (re.compile(r"#!?\[\s*allow\s*\("), "lint/warning suppression (#[allow(...)] / #![allow(...)])"),
    (re.compile(r"#\[\s*ignore\b"), "skipped test (#[ignore])"),
    (re.compile(r"\bunsafe\s*\{"), "unsafe block"),
]
for rs in sorted((root / "crates").rglob("*.rs")):
    rel = rs.relative_to(root).as_posix()
    for lineno, line in enumerate(rs.read_text(encoding="utf-8").splitlines(), 1):
        stripped = line.lstrip()
        if stripped.startswith("//"):
            continue
        for pat, desc in rust_bans:
            if pat.search(line):
                failures.append(f"{rel}:{lineno}: forbidden {desc}")

# 5. Anti-bypass scan in Lean 4 specs & proofs (no sorry/admit/axiom/unsafe escapes).
lean_bans = [
    (re.compile(r"\bsorry\b"), "sorry"),
    (re.compile(r"\badmit\b"), "admit"),
    (re.compile(r"\baxiom\b"), "axiom"),
    (re.compile(r"@\[?\s*(?:implemented_by|extern)\b"), "implemented_by/extern"),
]
for lean in sorted((root / "crates/psyapp-core/anneal/proof").rglob("*.lean")):
    rel = lean.relative_to(root).as_posix()
    text = lean.read_text(encoding="utf-8")
    # Strip block comments (/- ... -/) before scanning.
    text = re.sub(r"/-.*?-/", lambda m: "\n" * m.group(0).count("\n"), text, flags=re.S)
    for lineno, line in enumerate(text.splitlines(), 1):
        code = line.split("--", 1)[0]
        for pat, desc in lean_bans:
            if pat.search(code):
                failures.append(f"{rel}:{lineno}: forbidden Lean bypass ({desc})")

# 6. Anneal request.json structural & path check.
req_path = root / "crates/psyapp-core/anneal/request.json"
req = json.loads(req_path.read_text(encoding="utf-8"))
src_root = (req_path.parent / req["compilation"]["source_root"]).resolve()
for f in req["compilation"]["source_files"]:
    p = src_root / f
    if not p.is_file():
        failures.append(f"missing Anneal compilation source: {p}")

proof_root = (req_path.parent / req["proof"]["source_root"]).resolve()
for s in req["proof"]["sources"]:
    p = proof_root / s["path"]
    if not p.is_file():
        failures.append(f"missing Anneal proof source: {p}")

# 7. Anti-generic-LLM UI scan: block prohibited purple/violet/indigo hex accents in src/.
purple_hex = re.compile(r"#(?:6750a4|7c3aed|8b5cf6|6366f1|a855f7|9333ea)\b", re.I)
for rs in sorted((root / "src").rglob("*.rs")):
    rel = rs.relative_to(root).as_posix()
    for lineno, line in enumerate(rs.read_text(encoding="utf-8").splitlines(), 1):
        if purple_hex.search(line):
            failures.append(f"{rel}:{lineno}: forbidden purple/indigo color token (see references/design-system.md)")

# 8. Stage 03 check.md verdict hygiene (must start with 'pass' when present).
check_md = root / "stages/03-implementation/check.md"
if check_md.is_file():
    first_line = check_md.read_text(encoding="utf-8").splitlines()[0].strip()
    if first_line != "pass":
        failures.append(f"stages/03-implementation/check.md first line is '{first_line}' (expected 'pass')")

if failures:
    for msg in failures:
        print(f"FAIL: {msg}")
    sys.exit(1)

print("OK: MIR isolation, forbid(unsafe_code), zero WebView deps, zero suppressions/bypasses, anti-purple UI, and ICM check.md passed")
PY

echo "==> [3/5] Unit & property tests (psyapp-core, psyapp-storage, psyapp-docs)"
if command -v cargo-nextest >/dev/null 2>&1; then
  cargo nextest run -p psyapp-core -p psyapp-storage -p psyapp-docs
else
  cargo test -p psyapp-core -p psyapp-storage -p psyapp-docs
fi

echo "==> [4/5] Clippy static analysis (psyapp-core, psyapp-storage, psyapp-docs)"
cargo clippy -p psyapp-core -p psyapp-storage -p psyapp-docs --all-targets -- -D warnings

echo "==> [5/5] Google Anneal formal verification"
if command -v cargo-anneal >/dev/null 2>&1; then
  mkdir -p target/anneal
  ANNEAL_ARGS=(
    verify
    --request crates/psyapp-core/anneal/request.json
    --receipt-out target/anneal/psyapp-core-receipt.json
  )
  if [[ "$ALLOW_UNSANDBOXED" -eq 1 ]]; then
    ANNEAL_ARGS+=(--allow-unsandboxed-elaboration)
  fi
  if [[ "$REQUIRE_ANNEAL" -eq 1 ]]; then
    cargo anneal "${ANNEAL_ARGS[@]}"
  else
    echo "INFO: cargo-anneal is installed; pass --require-anneal to enforce formal verification failure as gate failure."
    cargo anneal "${ANNEAL_ARGS[@]}" || {
      echo "FAIL-REPORT: cargo anneal verify did NOT pass (see Receipt v3 at target/anneal/psyapp-core-receipt.json)"
      exit 1
    }
  fi
else
  if [[ "$REQUIRE_ANNEAL" -eq 1 ]]; then
    echo "FAIL: cargo-anneal is not installed (required by --require-anneal)"
    exit 1
  fi
  echo "SKIP: cargo-anneal not installed in PATH"
fi

echo "==> Verification gate complete (ALL checks passed)."
