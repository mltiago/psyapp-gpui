#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

REQUIRE_ANNEAL=0
if [[ "${1:-}" == "--require-anneal" ]]; then
  REQUIRE_ANNEAL=1
fi

echo "==> [1/5] ICM workspace link & input contract check"
python3 -I _tools/links.py

echo "==> [2/5] Anneal MIR isolation & request.json structural check"
python3 -I - <<'PY'
import json
import sys
import tomllib
from pathlib import Path

root = Path.cwd()
cargo_toml = tomllib.loads((root / "crates/psyapp-core/Cargo.toml").read_text(encoding="utf-8"))
normal_deps = cargo_toml.get("dependencies", {})
build_deps = cargo_toml.get("build-dependencies", {})
if normal_deps or build_deps:
    print(f"FAIL: psyapp-core must have zero normal/build dependencies for Anneal Profile v1 (found: {normal_deps}, {build_deps})")
    sys.exit(1)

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

print("OK: psyapp-core has 0 normal/build deps and all Anneal request.json files exist")
PY

echo "==> [3/5] Unit & property tests (psyapp-core)"
if command -v cargo-nextest >/dev/null 2>&1; then
  cargo nextest run -p psyapp-core
else
  cargo test -p psyapp-core
fi

echo "==> [4/5] Clippy static analysis (psyapp-core)"
cargo clippy -p psyapp-core --all-targets -- -D warnings

echo "==> [5/5] Google Anneal formal verification"
if command -v cargo-anneal >/dev/null 2>&1; then
  mkdir -p target/anneal
  cargo anneal verify \
    --request crates/psyapp-core/anneal/request.json \
    --receipt-out target/anneal/psyapp-core-receipt.json
else
  if [[ "$REQUIRE_ANNEAL" -eq 1 ]]; then
    echo "FAIL: cargo-anneal is not installed (required by --require-anneal)"
    exit 1
  fi
  echo "SKIP: cargo-anneal not installed in PATH (install from https://github.com/google/anneal and rerun with --require-anneal)"
fi

echo "==> All checks passed."
