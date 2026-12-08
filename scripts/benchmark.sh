#!/usr/bin/env bash
set -euo pipefail
output=$(cargo test held_out_prose_benchmark -- --nocapture 2>&1)
printf '%s\n' "$output"
actual=$(printf '%s\n' "$output" | sed -n 's/^BENCHMARK_JSON=//p')
test -n "$actual"
diff -u <(jq -S . evidence/benchmark-output.json) <(printf '%s\n' "$actual" | jq -S .)

