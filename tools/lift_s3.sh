#!/usr/bin/env bash
# Lift The Settlers III's S3.EXE to Rust: s3/lifted/s3main/src (not committed: derived from the game's code).
# Usage: tools/lift_s3.sh [game folder, default extracted/s3]
set -euo pipefail
cd "$(dirname "$0")/.."
game="${1:-extracted/s3}"
host=$(rustc -vV | sed -n 's/host: //p')
cargo build --release --target "$host" -p lift 2>&1 | grep -E "^error" -A6 || true
# The 27,000 functions go to 64 crates (s3/lifted/s3main-pNN) that compile in parallel and in little memory each;
# s3main only picks the crate by address.
# Widescreen: the 800x600 mode's sizes and what the 1024x768 selector asks for come from guest memory, which s3play
# fills before the game starts (`SLOTS` in s3/play/src/wide.rs; without widescreen the original's constants).
wide=(
  --imm-from 0x4c6e3f:0x7ff10000 --imm-from 0x4c75c6:0x7ff10000 --imm-from 0x4c75bf:0x7ff10000  # screen width (0x320)
  --imm-from 0x4c6e53:0x7ff10004 --imm-from 0x4c75df:0x7ff10004  # map view width (0x270)
  --imm-from 0x42cea0:0x7ff10008                                 # the width that means selector 2 (0x400)
  --imm-from 0x405ca1:0x7ff1000c --imm-from 0x405c9c:0x7ff10010  # selector 2: DirectDraw width, height (0x400, 0x300)
  --min-from 0x51b528:0x7ff10014                                 # map view width the camera's lower limit is worked out from
  --min-from 0x54cdcb:0x7ff10018                                 # map view width as the limit for redrawing only a strip after a jump up
)
# The save menu's list of slots: rows from one slot to the next, and the row the list ends at (7, 0x5a; s3/play/src/slotmenu.rs).
slots=(--imm-from 0x4c24bb:0x7ff1001c --imm-from 0x4c24be:0x7ff10020)
# Naming the save slots: s3play looks in at these instructions (s3/play/src/slotmenu.rs; nothing happens without --slot-names).
hooks=(--hook 0x52e413 --hook 0x52e679 --hook 0x53dcc6 --hook 0x47be0a)
# Changes to the program itself: where the panel of a building site shows "0 % planiert".
hooks+=(--patch tools/lift/S3.EXE.patch.tsv)
rm -rf s3/lifted/s3main/src s3/lifted/s3main-p*/src
"target/$host/release/lift" "$game/S3.EXE" tools/lift/functions/S3.EXE.tsv s3/lifted/s3main/src --parts s3/lifted/s3main-p 64 --prefix s3_ "${wide[@]}" "${slots[@]}" "${hooks[@]}" "${@:2}"
# The Indeo 5 video codec the game's movies use (a Video for Windows driver: DriverProc).
rm -rf s3/lifted/ir50/src
"target/$host/release/lift" "$game/ir50_32.dll" /nonexistent.tsv s3/lifted/ir50/src
