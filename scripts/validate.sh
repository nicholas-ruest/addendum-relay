#!/usr/bin/env bash
set -euxo pipefail
repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$repo_root"
mkdir -p evidence/screenshots evidence/logs

jq -e 'length >= 20 and all(.[]; (.crate|length)>0 and (.responsibility|length)>15 and (.test|length)>0)' docs/crate-inventory.json >/dev/null
jq -e 'length >= 25 and all(.[]; (.id|test("^ADR-[0-9]{4}$")) and (.file|length)>0)' docs/adr-inventory.json >/dev/null
jq -e 'length == 10 and all(.[]; (.aggregate|length)>0 and (.invariants|length)>0 and (.events|length)>0 and (.ports|length)>0 and (.anti_corruption|length)>0 and (.crates|length)>0 and (.primary_crate|length)>0 and (.event_type|length)>0 and (.port_trait|length)>0)' docs/ddd-inventory.json >/dev/null
while IFS= read -r crate; do test -f "crates/$crate/Cargo.toml"; done < <(jq -r '.[].crate' docs/crate-inventory.json)
inventory_crates="$(mktemp)"
workspace_crates="$(mktemp)"
crate_tests="$(mktemp)"
trap 'rm -f "$inventory_crates" "$workspace_crates" "$crate_tests"' EXIT
jq -r '.[].crate' docs/crate-inventory.json | sort > "$inventory_crates"
cargo metadata --no-deps --format-version 1 | jq -r '.workspace_members as $members | .packages[] | select(.id as $id | $members | index($id)) | .name' | sort > "$workspace_crates"
diff -u "$workspace_crates" "$inventory_crates"
substantive_crates=0
while IFS= read -r crate; do
  production_lines="$(find "crates/$crate/src" -type f -name '*.rs' -print0 | xargs -0 awk 'NF && $0 !~ /^[[:space:]]*\/\//' | wc -l | tr -d ' ')"
  if test "$production_lines" -ge 30; then substantive_crates=$((substantive_crates + 1)); fi
done < "$inventory_crates"
test "$substantive_crates" -ge 20
while IFS= read -r adr; do test -f "$adr"; grep -q '^Status: Accepted$' "$adr"; grep -q '^## Context$' "$adr"; grep -q '^## Alternatives$' "$adr"; grep -q '^## Decision$' "$adr"; grep -q '^## Tradeoffs and consequences$' "$adr"; grep -q '^## Validation evidence$' "$adr"; done < <(jq -r '.[].file' docs/adr-inventory.json)
while IFS=$'\t' read -r crate event_type port_trait; do
  source="crates/$crate/src/lib.rs"
  test -f "$source"
  rg -q "pub enum $event_type" "$source"
  rg -q "pub trait $port_trait" "$source"
  rg -q 'port\.publish\(' "$source"
done < <(jq -r '.[] | [.primary_crate, .event_type, .port_trait] | @tsv' docs/ddd-inventory.json)
test "$(find assets -maxdepth 1 -name '*.svg' | wc -l | tr -d ' ')" -ge 4
for svg in assets/*.svg; do xmllint --noout "$svg"; grep -Eq '<animate|<animateMotion|<animateTransform' "$svg"; grep -q '<title' "$svg"; grep -q '<desc' "$svg"; done
grep -q '^MIT License$' LICENSE
test "$(find web/src -type f -name '*.js' | wc -l | tr -d ' ')" -eq 0
grep -q '"license": "MIT"' web/package.json
grep -q 'license.workspace = true' crates/wasm-api/Cargo.toml

cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
while IFS=$'\t' read -r crate test_name; do
  cargo test -p "$crate" --all-features -- --list > "$crate_tests" 2>&1
  rg -q "(^|::)${test_name}: test$" "$crate_tests"
done < <(jq -r '.[] | [.crate, .test] | @tsv' docs/crate-inventory.json)
cargo test --workspace --all-features
cargo build --workspace --all-features --release
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps
# Internal path crates are published as one source workspace, so registry-only
# verification cannot resolve them before publication. Release build/tests above
# are the compile proof; this gate still previews every distributable tarball.
cargo package --workspace --allow-dirty --no-verify
test "$(find target/package -maxdepth 1 -name '*.crate' | wc -l | tr -d ' ')" -ge 20
if command -v cargo-audit >/dev/null; then cargo audit; else exit 1; fi
if rg -n 'unsafe[[:space:]]+(fn|trait|impl)|unsafe[[:space:]]*\{' crates --glob '*.rs'; then exit 1; fi

cargo run --quiet -p benchmark-cli > evidence/frontier-benchmark.json
jq -e '.calibration_fixtures == 12 and .held_out_fixtures == 36 and .candidate_recall >= 0.95 and .false_safe == 0 and .replay_mismatches == 0 and .minutes_reduction >= 0.20' evidence/frontier-benchmark.json >/dev/null

cd web
npm ci --verbose
npm run wasm
npm run typecheck
npm run lint
npm test
npm run build
npm audit --omit=dev
npm run test:e2e
cd "$repo_root"

./scripts/language-inventory.sh
git diff --check
git status --short > evidence/logs/worktree-status.txt
git rev-parse HEAD > evidence/logs/candidate-sha.txt 2>/dev/null || echo UNCOMMITTED > evidence/logs/candidate-sha.txt
find web/dist -type f -print0 | sort -z | xargs -0 shasum -a 256 > evidence/logs/dist-sha256.txt
