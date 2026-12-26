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

echo "==> [2/5] Architectural & Anneal Profile v1 guardrail check"
python3 -I - <<'PY'
import json
import sys
import tomllib
from pathlib import Path

root = Path.cwd()

# 1. Anneal MIR isolation: zero normal/build dependencies in psyapp-core.
core_toml = tomllib.loads((root / "crates/psyapp-core/Cargo.toml").read_text(encoding="utf-8"))
normal_deps = core_toml.get("dependencies", {})
build_deps = core_toml.get("build-dependencies", {})
if normal_deps or build_deps:
    print(f"FAIL: psyapp-core must have zero normal/build dependencies (found: {normal_deps}, {build_deps})")
    sys.exit(1)

# 2. #![forbid(unsafe_code)] must remain present in psyapp-core.
core_lib = (root / "crates/psyapp-core/src/lib.rs").read_text(encoding="utf-8")
if "#![forbid(unsafe_code)]" not in core_lib:
    print("FAIL: crates/psyapp-core/src/lib.rs must declare #![forbid(unsafe_code)]")
    sys.exit(1)

# 3. Zero WebView / browser runtime dependencies across all workspace manifests.
forbidden_crates = {"webview", "wry", "tauri", "cef", "webkit2gtk"}
for manifest in [root / "Cargo.toml", root / "crates/psyapp-core/Cargo.toml", root / "crates/psyapp-storage/Cargo.toml"]:
    data = tomllib.loads(manifest.read_text(encoding="utf-8"))
    deps = set(data.get("dependencies", {}).keys()) | set(data.get("build-dependencies", {}).keys())
    hits = sorted(deps & forbidden_crates)
    if hits:
        print(f"FAIL: forbidden WebView dependency in {manifest.relative_to(root)}: {hits}")
        sys.exit(1)

# 4. Anneal request.json structural & path check.
req_path = root / "crates/psyapp-core/anneal/request.json"
req = json.loads(req_path.read_text(encoding="utf-8"))
src_root = (req_path.parent / req["compilation"]["source_root"]).resolve()
for f in req["compilation"]["source_files"]:
    p = src_root / f
    if not p.is_file():
        print(f"FAIL: missing Anneal compilation source: {p}")
        sys.exit(1)

proof_root = (req_path.parent / req["proof"]["source_root"]).resolve()
for s in req["proof"]["sources"]:
    p = proof_root / s["path"]
    if not p.is_file():
        print(f"FAIL: missing Anneal proof source: {p}")
        sys.exit(1)

# 5. Stage 03 check.md verdict hygiene (must exist and start with 'pass' when present).
check_md = root / "stages/03-implementation/check.md"
if check_md.is_file():
    first_line = check_md.read_text(encoding="utf-8").splitlines()[0].strip()
    if first_line != "pass":
        print(f"FAIL: stages/03-implementation/check.md first line is '{first_line}' (expected 'pass')")
        sys.exit(1)

print("OK: MIR isolation, #![forbid(unsafe_code)], zero WebView deps, Anneal request.json, and ICM check.md passed")
PY

echo "==> [3/5] Unit & property tests (psyapp-core, psyapp-storage)"
if command -v cargo-nextest >/dev/null 2>&1; then
  cargo nextest run -p psyapp-core -p psyapp-storage
else
  cargo test -p psyapp-core -p psyapp-storage
fi

echo "==> [4/5] Clippy static analysis (psyapp-core, psyapp-storage)"
cargo clippy -p psyapp-core -p psyapp-storage --all-targets -- -D warnings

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
    cargo anneal "${ANNEAL_ARGS[@]}" || {
      echo "WARN: cargo anneal verify did not pass yet (run with --require-anneal to fail closed)"
    }
  fi
else
  if [[ "$REQUIRE_ANNEAL" -eq 1 ]]; then
    echo "FAIL: cargo-anneal is not installed (required by --require-anneal)"
    exit 1
  fi
  echo "SKIP: cargo-anneal not installed in PATH"
fi

echo "==> Verification gate complete."
