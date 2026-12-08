#!/usr/bin/env bash
set -euo pipefail
rg -q 'SCV1' contracts/flexbuffer-envelope.md src/lib.rs
rg -q 'schema_version' contracts/flexbuffer-envelope.md src/lib.rs web/src/types.ts
rg -q 'receipt_hash' src/lib.rs web/src/types.ts
rg -q 'google-flatbuffers-flexbuffers' contracts/flexbuffer-envelope.md src/lib.rs

