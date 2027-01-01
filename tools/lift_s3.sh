#!/usr/bin/env bash
# Lift The Settlers III's S3.EXE to Rust: s3/lifted/s3main/src (not committed: derived from the game's code).
# Usage: tools/lift_s3.sh [game folder, default extracted/s3]
set -euo pipefail
cd "$(dirname "$0")/.."
game="${1:-extracted/s3}"
cargo build --release -p lift 2>&1 | grep -E "^error" -A6 || true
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
  --imm-from 0x4c6e21:0x7ff10040 --imm-from 0x4c75b5:0x7ff10040  # screen and map view height (0x258)
  --min-from 0x54cdcb:0x7ff10018                                 # map view width as the limit for redrawing only a strip after a jump up
)
# The object that holds what a frame shows starts with a grid of the visible map tiles: 130 columns of 130 tiles of 48
# bytes, never checked, and 1280x720 needs 141 columns. 20 more go in (0x1e780 bytes), so what follows the grid moves
# back: every instruction that uses a field there, and the object's size (0x51f16b). The number of rows stays: the code
# works out a tile as row + 130 * column.
grid_fields=(
  405a74=c66d8 405a8a=c66c4 405ab2=c66c4 405abc=c66c8 405ac6=c66cc 405ad7=c65c0
  4b3314=c771c 4b3328=c6928 4b3338=c691c 4b336e=c691c 4b3387=c6920 4b33a4=c6910
  4b33b2=c690c 4b33c6=c6918 4b33de=c6928 4b33e5=c6910 4b33f2=c690c 4b3405=c6918
  4b342a=c6920 4b3446=c6910 4b344e=c6928 4b345e=c690c 4b3472=c6918 4b348a=c692c 4b34a2=c692c
  4c245e=c65d4 4d82fc=c66d4 4d8318=c66c0 4d833d=c66e8 4d8474=c66d4 4d8497=c66c8 4d84a7=c66c4 4d851f=c66d0 4d85b2=c66ec
  51f16b=c7720 51f1f8=c636c 51f88c=c66c0 51f8a3=c66d4 51f8b6=c66d0 51f8f8=c66d0 51f92b=c66d8 51f95a=c690c 51f98a=c771c
  5234aa=c65c0 5234c6=c66c0 5234cc=c66c4 5234d2=c66c8 5234d8=c66cc 5234ea=c66d8 523502=c690c
  62f43c=c65c0 62f44b=c66c0 642cdc=c65c0 642ceb=c66c0 642d02=c66d8
)
# The list of effects (the dust of a demolished building, for one) follows the grid too, but the loop that fills in an
# effect works its place out in steps of 4 bytes: lea eax,[eax+eax*8+0x31a49], then eax*4. So 0x1e780 / 4 is added there.
grid_fields_by_4=(4b3347=31a49)
grid=(--add-const "1e780:$(IFS=,; echo "${grid_fields[*]}")" --add-const "79e0:$(IFS=,; echo "${grid_fields_by_4[*]}")")
# The save menu's list of slots: rows from one slot to the next, and the row the list ends at (7, 0x5a; s3/play/src/slotmenu.rs).
slots=(--imm-from 0x4c24bb:0x7ff1001c --imm-from 0x4c24be:0x7ff10020)
# Naming the save slots: s3play looks in at these instructions (s3/play/src/slotmenu.rs; nothing happens without --slot-names).
hooks=(--hook 0x52e413 --hook 0x52e679 --hook 0x53dcc6 --hook 0x47be0a)
# Before and after the loops that draw the objects on the map (s3/play/src/hd.rs; nothing happens without --hd).
hooks+=(--hook 0x4b34d1 --hook 0x4b366a)
# The texts of the running game: before a part of their mask is cleared, and before it is put on the picture (s4/host/src/sharptext.rs).
hooks+=(--hook 0x4d65e0 --hook 0x4d6740)
# The graphics of the panel on the left: texts stay off the preview of a building (s3/play/src/room.rs).
hooks+=(--hook 0x5fadb0 --hook 0x5f64c0)
# Changes to the program itself: where the panel of a building site shows "0 % planiert".
hooks+=(--patch tools/lift/S3.EXE.patch.tsv)
rm -rf s3/lifted/s3main/src s3/lifted/s3main-p*/src
"target/release/lift" "$game/S3.EXE" tools/lift/functions/S3.EXE.tsv s3/lifted/s3main/src --parts s3/lifted/s3main-p 64 --prefix s3_ "${wide[@]}" "${grid[@]}" "${slots[@]}" "${hooks[@]}" "${@:2}"
# The Indeo 5 video codec the game's movies use (a Video for Windows driver: DriverProc).
rm -rf s3/lifted/ir50/src
"target/release/lift" "$game/ir50_32.dll" /nonexistent.tsv s3/lifted/ir50/src
