#!/usr/bin/env bash
set -euo pipefail
bash -n scripts/*.sh
export RUSTDOCFLAGS="-D warnings"
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release --all-features
cargo doc --no-deps --all-features
cargo package --allow-dirty
if rg -n --glob '*.rs' '\bunsafe\b' src | rg -v 'forbid\(unsafe_code\)'; then exit 1; fi
cargo audit
npm ci
npm run wasm
npm run typecheck
npm run lint
npm test
npm run build
npm run audit:prod
./scripts/contract-drift.sh
./scripts/benchmark.sh
mkdir -p docs/screenshots
npm run e2e
test -s docs/screenshots/desktop.png
test -s docs/screenshots/mobile.png
for svg in docs/assets/*.svg; do xmllint --noout "$svg"; done
./scripts/language-inventory.sh

