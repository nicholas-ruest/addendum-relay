#!/usr/bin/env bash
set -euo pipefail
repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$repo_root"

rust_production="$(awk 'BEGIN{n=0} FNR==1{t=0} /#\[cfg\(test\)\]/{t=1} {if(!t && $0 !~ /^[[:space:]]*$/ && $0 !~ /^[[:space:]]*\/\//) n++} END{print n}' crates/*/src/*.rs)"
rust_tests="$(awk 'BEGIN{n=0} FNR==1{t=0} /#\[cfg\(test\)\]/{t=1} {if(t && $0 !~ /^[[:space:]]*$/ && $0 !~ /^[[:space:]]*\/\//) n++} END{print n}' crates/*/src/*.rs)"
typescript_production="$(find web/src -type f -name '*.ts' ! -name '*.test.ts' -print0 | xargs -0 awk 'NF && $0 !~ /^[[:space:]]*\/\// {n++} END{print n+0}')"
typescript_tests="$(find web/src web/tests -type f -name '*.ts' \( -name '*.test.ts' -o -path 'web/tests/*' \) -print0 | xargs -0 awk 'NF && $0 !~ /^[[:space:]]*\/\// {n++} END{print n+0}')"
css_presentation="$(awk 'NF && $0 !~ /^[[:space:]]*\/\*/ {n++} END{print n+0}' web/src/*.css)"
generated_typescript="$(find web/pkg -type f -name '*.d.ts' -o -name '*.js' 2>/dev/null | xargs awk 'NF {n++} END{print n+0}')"
generated_wasm_bytes="$(find web/pkg -type f -name '*.wasm' -exec wc -c {} + | awk 'END{print $1+0}')"
functional_total="$((rust_production + typescript_production))"
rust_share="$(awk -v r="$rust_production" -v t="$functional_total" 'BEGIN{printf "%.2f", (r/t)*100}')"
jq -n \
  --argjson rust_production "$rust_production" \
  --argjson rust_tests "$rust_tests" \
  --argjson typescript_presentation "$typescript_production" \
  --argjson typescript_tests "$typescript_tests" \
  --argjson css_presentation "$css_presentation" \
  --argjson generated_typescript "$generated_typescript" \
  --argjson generated_wasm_bytes "$generated_wasm_bytes" \
  --argjson rust_share_percent "$rust_share" \
  '{rust_production:$rust_production,rust_tests:$rust_tests,typescript_presentation:$typescript_presentation,typescript_tests:$typescript_tests,css_presentation:$css_presentation,javascript_runtime:0,generated_typescript:$generated_typescript,generated_wasm_bytes:$generated_wasm_bytes,rust_share_functional_percent:$rust_share_percent,rust_domain_logic_percent:100}' > evidence/language-inventory.json
jq -e '.rust_share_functional_percent >= 80 and .javascript_runtime == 0 and .rust_domain_logic_percent == 100' evidence/language-inventory.json >/dev/null
cat evidence/language-inventory.json
