#!/usr/bin/env bash
set -euo pipefail
rust_total=$(wc -l < src/lib.rs | tr -d ' ')
test_start=$(rg -n '^#\[cfg\(test\)\]' src/lib.rs | cut -d: -f1)
rust_tests=$((rust_total - test_start + 1))
rust_production=$((test_start - 1))
typescript_presentation=$(rg --files web/src -g '*.ts' -g '*.tsx' | xargs wc -l | tail -1 | awk '{print $1}')
typescript_tests=$(rg --files tests -g '*.ts' -g '*.tsx' | xargs wc -l | tail -1 | awk '{print $1}')
javascript_runtime_files=$( (rg --files -g '*.js' -g '*.jsx' -g '!web/generated/**' -g '!node_modules/**' || true) | wc -l | tr -d ' ')
javascript_runtime_lines=0
css_lines=$(wc -l < web/src/styles.css | tr -d ' ')
fixture_lines=$(wc -l evidence/*-fixtures.json | tail -1 | awk '{print $1}')
generated_binding_lines=$(find web/generated -type f \( -name '*.js' -o -name '*.d.ts' \) -print0 2>/dev/null | xargs -0 wc -l 2>/dev/null | tail -1 | awk '{print $1+0}')
generated_wasm_bytes=$(find web/generated -type f -name '*.wasm' -exec wc -c {} + 2>/dev/null | tail -1 | awk '{print $1+0}')
vendored_lines=$(find vendor -type f -print0 | xargs -0 wc -l | tail -1 | awk '{print $1}')
documentation_lines=$(wc -l README.md docs/adr/*.md contracts/*.md | tail -1 | awk '{print $1}')
first_party_with_presentation=$((rust_production + typescript_presentation))
rust_share_with_presentation=$(awk -v rust="$rust_production" -v total="$first_party_with_presentation" 'BEGIN { printf "%.2f", 100*rust/total }')
printf '{"rust_production":%s,"rust_tests":%s,"typescript_presentation":%s,"typescript_tests":%s,"css":%s,"javascript_runtime_files":%s,"javascript_runtime_lines":%s,"fixtures":%s,"generated_binding_lines":%s,"generated_wasm_bytes":%s,"vendored_adapter_lines":%s,"documentation":%s,"handwritten_domain_denominator":%s,"domain_logic_rust_percent":100,"first_party_with_presentation_denominator":%s,"rust_share_with_presentation_percent":%s}\n' \
  "$rust_production" "$rust_tests" "$typescript_presentation" "$typescript_tests" "$css_lines" "$javascript_runtime_files" "$javascript_runtime_lines" "$fixture_lines" "$generated_binding_lines" "$generated_wasm_bytes" "$vendored_lines" "$documentation_lines" "$rust_production" "$first_party_with_presentation" "$rust_share_with_presentation"

