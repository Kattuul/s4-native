#!/usr/bin/env bash
# Instruction conformance: lift every instruction form of the game's code and
# compare with the processor (under Wine). S4_X86_ITERS runs per form,
# S4_X86_ONLY filters by text. The game folder is $S3_GAME (default extracted/s3).
set -euo pipefail
cd "$(dirname "$0")/.."
host=$(rustc -vV | sed -n 's/host: //p')
cargo build --release --target "$host" -p lift 2>&1 | grep -E "^error" -A6 || true
game=${S3_GAME:-extracted/s3}
if [[ ! -s s4/x86test/src/cases.rs || -n "${REGEN:-}" ]]; then "target/$host/release/lift" cases s4/x86test/src/cases.rs "$game/S3.EXE" "$game/ir50_32.dll"; fi
exec tools/test.sh -p s4-x86test -- --nocapture "$@"
