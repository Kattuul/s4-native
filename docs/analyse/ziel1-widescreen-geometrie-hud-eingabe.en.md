# WP4 – Widescreen geometry, HUD and input

[Deutsch](ziel1-widescreen-geometrie-hud-eingabe.md) · **English**

**Evidence ID:** ZIEL1-WP4-STATIC-001

**Status:** partly completed

**Limit of the statements:** Static analysis of artefacts and instructions only, plus expressly marked, reused evidence. "Observed" means observation on the artefact or in identified evidence, not at run time. Minimap, right-drag, pitch and several layout semantics are still open; no complete examination of widescreen and no patch strategy is claimed. WP2 and WP3 remain documented as blocked.

## 1. Sources, versions and separation of evidence

| Source | Use | Limit |
|---|---|---|
| Target `extracted/gog/S3.EXE` | SHA-256 `00a925cfdcfc3349b5d0f3b8a4c312f01b813e363b4464f6f3d6de17804d950b` | Confirmed by the main agent (HA) with `sha256sum`; Git clean at `e8954030bffea5138dfdd4770c3cfc2e8d0ddffc` |
| **HA** – main agent's cross-check | Read-only objdump/xxd/jq/Git calls; commands in section 8 | Targeted spot checks, no complete repetition of the SA census |
| **SA** – WP4 subsession `b02d2d68-9e88-4f70-bd8e-38ddfa5ab4ac` | Initial report, six REA calls and compact addendum | Because of `--no-retain`, new REA records were not independently opened by HA; summary-only limits remain |
| **WP1–WP3** | Committed docs `ziel1-resolution-registry.md`, `ziel1-directdraw-scrollmode.md`, `ziel1-modustabelle-groessenverbraucher.md` | Their reservations continue to apply, in particular origin of EDI, wParam, desync and unknown indirect targets |

**New SA REA environment:** REA 7.2.0, Ghidra 12.2, JDK 27.0.1.1. Analysis profile digest `3b992a7c21961798d8d13a284838fa10ee95d81905cf20519406eca630428e57`, `sources_sha256=41670b65f046fb48507b183808cd80fffc9415f75c14540a8873fb1ceec36aff`, `mapping_sha256=55a7964dc0bcdf067484a281c658e6ca8457a49405e0ea9dbd080366ee4c3198`.

**Older evidence:** REA 7.0.0/Ghidra 12.2, profile digest `bd30f670777314b7c04bf712ce8028ecc40bb3ccb5e281e3e225c111922719e9`. Old and new profiles/evidence IDs are not mixed or automatically treated as comparable.

## 2. Inventory of the evidenced 4:3 assumptions

The following list has been evaluated completely within the named limits of the search but, because of open areas, is not proven to be a complete inventory of the game.

| # | Observed | Derived | Open / limit |
|---|---|---|---|
| 1 | In the decoded selector paths `0x405c80`, `0x4c6d70` and `0x4c74c0–0x4c7800` there are three modes: 640×480, 800×600 and 1024×768, each 16 BPP. | The original modes are 4:3 throughout. | No global absence of a slot; WP1 registry clamp with the EDI reservation and open contexts such as `0x4c6f88`. |
| 2 | Active mode block `0x730f08–0x730f40` with mode number, width, height, BPP, copy of the height and layout metrics `0x730f18–0x730f40`; static initial values correspond to 640×480. | The block controls resolution-dependent presentation and layout. | Actual run-time writes and semantics of each metric not observed. |
| 3 | Two writers are not identical: in the 640 block `0x4c6dd9` writes the value `5` to `0x730f2c`, `0x4c7546` the value `4`. Width, height and BPP agree; further fields use registers instead of immediates. | Different paths can produce different layout states. | Which path runs when, and why the difference exists, is open. |
| 4 | For all three modes, numerically `0x730f18 = 0x730f0c − 0x730f24`: 504=640−136, 624=800−176, 808=1024−216. | `0x730f18` is a candidate for the width of the viewport/game view, `0x730f24` a right-hand strip. | Semantics and viewport height open; arithmetic alone proves no use. |
| 5 | Constructor `0x40d170` writes `+0x8c=800`, `+0x90=600`, `+0x94=16` and further config defaults. | The config can feed an 800×600 init path. | Constructor's `this` with `0x7a7af0` only derived; no run-time defaults observed. |
| 6 | After `0x412290()!=0`, `0x497dee/0x497df8` overwrites only width/height with 640/480. In addition `0x498c1c` calls MoveWindow with `0x280/0x1e0`; SA REA assigns the place to procedure `0x4988d0`. | At least two hard 640×480 paths must be handled for widescreen. | Trigger conditions, origin of hwnd and callers of `0x4988d0` open. |
| 7 | GetClientRect at `0x498ac4`, ClientToScreen at `0x498add`; ClipCursor at `0x45d10d` and `0x45d2e6`. | Window/client rectangles and cursor mapping are relevant to the resolution. | Complete data flows of the rectangles and further indirect calls open. |
| 8 | ClipCursor at `0x45d0ee–0x45d10d` builds a 1×1 RECT: left/top from the point, right/bottom each point+1. | Position-based fixing of the cursor for a relative mouse is plausible. | Not "point ±1"; source of the point and purpose of all calls in between open. |
| 9 | SA reports delta accumulation `0x45cea0` with event handover `0x4309c0` as well as GDI and DirectInput mouse paths. | Delta-based mouse values can be independent of the resolution, ClientToScreen paths rather not. | SA finding not completely reproduced by HA; DI details and resetting of the cursor open. |
| 10 | Edge candidate `0x533a40` reads `0x730f24`, `0x730f0c`, `0x730f10` and uses 5, 20, 37 as well as margins 10/32 and `sar 1`. SA REA assigns the place to `FUN_00524fa0`. | Dynamic screen limits and a candidate for edge scrolling. | Whether it actually is edge scrolling, and mega-function versus Ghidra boundary artefact, open. |
| 11 | `0x53ca43–0x53ca70` reads config `+0x78`, `+0x7c` and `+0x80`; after `+0x7c`, `shl eax,2` follows. The ScrollSpeed string is at `0x6971ac`. | ScrollMode/ScrollSpeed influence scrolling and adjacent state values. | Further consumers and semantics open. `0x44b620` is only a generic getter with `ecx=edi`, not a confirmed config consumer. |
| 12 | ScrollSpeed store `0x40e185` and constructor value `+0x7c=5` are statically visible; the branch `0x40e1bb` is unreachable under the decoded signed comparisons. | No effective ScrollSpeed clamp can be derived from `0x40e1bb`. | Out-of-range behaviour and intention of the code open; no run-time proof. |
| 13 | SA reports centring logs/handlers at `0x4dd910` and `0x592691` with WORD tables `0x5926aa–0x5926c7`. | Centring takes place in map coordinates and is projected through viewport metrics. | Right-drag not positively identified; `0x45ce10` dossier summary only, button decoding open. |
| 14 | Raw GUID at `0x65a918`: `{593817A0-7DB3-11CF-A2DE-00AA00B93356}`. | From the API side interpretable as `CLSID_DirectDrawClipper`. | Use of the clipper open; a negative string search proves no absence. |
| 15 | For `0x730f18` SA REA reports 32 typed references (6 WRITE, 26 READ) and for `0x730f28` 34 (6 WRITE, 28 READ). | Both fields are read intensively; `0x730f28` is only a minimap candidate. | Function contexts and semantics are missing; derive no assignment to the minimap from the number of references or `imul` alone. |

## 3. State of the eight WP4 areas

| Area | Observed / confirmed | Open and assessment |
|---|---|---|
| Backbuffer/surfaces | WP2/HA: CreateSurface chain `0x5bf800 → 0x5bec80`, pixel-format copy `desc+0x48`; SA summary confirms `FUN_005bf800` with 46 instructions, 3 blocks, 2 callers and 3 callees. | Pitch/`lPitch`/`Desc+0x10`, origin of the surface size, identity of the backbuffer object and exact desc version open. Ghidra 2 callers versus objdump 3 call sites unclarified. |
| Viewport/clipper | Arithmetic `0x730f18=width−0x730f24`; GetClientRect/ClientToScreen/MoveWindow and ClipCursor places; clipper GUID present. | Viewport height and semantics of the metrics, source of the clip rect and actual use of the DDraw clipper open. |
| Camera/map section | Readers of the mode block, edge candidate and SA centring handler; proximity of asserts to LogicDraw/landscape. | Exact projection formula, map limits, recalculation on a mode change and assignment of large regions to modules open. |
| HUD/menus | According to SA complete immediate/register values of the two writers; menu/dialog asserts and `<CENTER>` markup as candidates. | Semantics of the layout metrics, concrete HUD anchors and need for redesign open in detail. File paths in asserts are only approximations. |
| Minimap | According to SA REA `0x730f28` has 34 typed references; "Karte" (map) string and `CLandscapeSurface` only as candidates. | **Largely open:** code area, size consumers, centring on click and semantics. Derive no claim about the minimap from `0x730f28≈W/5`. |
| Mouse/cursor | MoveWindow 640×480, ClientToScreen/GetClientRect, ClipCursor 1×1, SA delta path and two kinds of mouse. | DI details, resetting of the cursor, GetSystemMetrics metric and exact rect data flow open. |
| Screen edges/edge scrolling | `0x533a40` with dynamic mode block values and fixed thresholds; ScrollConfig and `0x53ca43` confirmed. | Edge scrolling not positively proven; keyboard scrolling, `FUN_00524fa0` boundary and further ScrollMode consumers open. |
| Right-drag/centring | SA centring logs and handlers; `FUN_0045ce10` confirmed as a function of its own with 28 instructions. | **Right-drag not resolved.** Dossier over budget, summary only; button decoding, double click and semantics of `0x590c80`/`0x5199e0` open. |

## 4. Conceptual need for changes for real widescreen

This is an inventory of what needs checking and changing, not a patch strategy and not code:

1. An additional mode would have to be handled in **all** relevant selector and writer paths including all layout metrics, not only in width/height. Currently no fourth slot is evidenced in the decoded paths.
2. The semantics of `0x730f18` and `0x730f24` must be clarified before it is decided which area should grow horizontally and which should stay constant. Real widescreen means a visible section of the map instead of stretching or cropping.
3. Both hard 640×480 paths (`0x497d50` and MoveWindow `0x4988d0`) and window/client rectangles must be included in the inventory check.
4. Cursor mapping must be assessed separately for ClientToScreen/rectangle paths and delta paths. The 1×1 ClipCursor rectangle must not be assumed unchecked to be independent of position.
5. HUD anchoring, minimap, edge scrolling and right-drag can be changed only after their semantics have been clarified. Missing evidence is a blocker for a responsible implementation here, not room for assumptions.
6. The differing values of the writers and register-dependent fields must be preserved for each path or deliberately unified; equating them automatically would be unproven.

## 5. Areas deliberately to be left unchanged

- Game logic, guest coordinates and saved games according to `AGENTS.md`.
- Map coordinates of centring and existing transitions of game state; SA regions around `0x4dd8e5–0x4dd95e` and `0x5926aa–0x5926ca` are candidates for this, not an exhaustive module boundary.
- Save/pathing candidates from proximity of asserts: `GameDataSave.cpp` `0x509e3e–0x50ab92`, `SaveGames.cpp` `0x4a61fc–0x4a673e`, `Pathing.cpp` `0x4a2613–0x4a4ae5`. These regions are not proven to be a complete delimitation of save/logic code.
- ScrollMode/ScrollSpeed semantics and the three existing original 4:3 modes including their path-specific layout values.
- Saved-game formats and existing registry compatibility; no migration or change of guest-side coordinates.

## 6. Regression and later test criteria

### 6.1 4:3 regressions

- All three original modes remain selectable and stable; mode block values correspond to the original tables for each execution path including the documented differences between writers.
- No 640×480 fallback outside the original fallback path; MoveWindow and client rectangles behave as before.
- HUD and menus stay pixel-identical in 4:3; `<CENTER>` alignment and minimap stay unchanged.
- Mouse deltas, ClipCursor, cursor mapping and edge thresholds stay unchanged.
- ScrollMode/ScrollSpeed and centring in map coordinates stay unchanged.
- Existing saved games can be loaded identically; no change to guest coordinates or contents of saves.

### 6.2 Later tests for 16:9, 16:10 and ultrawide

- The visible section of the map grows horizontally without stretching or cropping.
- HUD and menus are completely visible and correctly anchored; the minimap stays proportional and clickable.
- The cursor covers the whole client area; relative mouse and absolute position mapping stay consistent.
- Edge scrolling works at all four edges with the new limits; centring is in the middle of the new viewport.
- No unexpected 640×480 fallback in the widescreen path.
- Switching back to 4:3 without a restart, and saved-game compatibility in both directions.

These are test criteria, not tests that have been run or run-time proofs.

## 7. New SA REA evidence and its limits

| Topic | Complete evidence ID(s) | Scope read / limit |
|---|---|---|
| Pitch/surfaces `0x5bf800` | Dossier `ev_5b1f7a33ca9e96f948f33416b6f594ff45db11f419c5a2d28f2d3a7e58528fba`; summary `ev_bf171381189625f013494c732261e10071614172a2e11bb57c5867d2392f77ca` | Dossier of 64577 bytes not read; summary only. Pitch and object context open. |
| Edge `0x533a40` | Dossier `ev_3505fdab2b93072c412e1856a29a556ee72602e83400d057c47a4fee8d4c0213`; summary `ev_29582003274bd16cff33cf0cb33ec2e3bec65ce3a8f5b93953f050b50c69e9ca` | Dossier of about 10.4 MB not read; summary only. Edge semantics and function boundary open. |
| Mouse/right-drag `0x45ce10` | Dossier `ev_d1ad22baff1e09b58a78d618ab3e6633bc6af57ff6961a53714b0db69b5f73f3`; summary `ev_7a4a3ce1209fd2f877bb789361868353434558d967eabc1630ac4d714af17d88` | Dossier of 41767 bytes not read; summary only. Button decoding open. |
| Viewport metric `0x730f18` | `ev_061a710299e831288e858109d89da11064d06445ff1d20b3213c0d9f9644f689` | SA reports completely inline: 32 typed references, 6 WRITE and 26 READ; semantics/function context open. |
| Minimap candidate `0x730f28` | `ev_ee98be45a295f8b9f7762350362725e550b6f9c139c438417ac16cf22ef44053` | SA reports completely inline: 34 references, 6 WRITE and 28 READ; no minimap semantics can be derived from this. |
| MoveWindow `0x498c1c` | `ev_b66e86fda3c98c3425d5f979746b83c90b88341df2a5bd5c1ff33d42910e7a98` | SA reports completely inline: procedure `0x4988d0`, COMPUTED_CALL through IAT `0x6552c8`; callers open. |

All new records named are statements by SA from the WP4 session and, because of `--no-retain`, were not independently opened by HA. The agreement in number 32=32 and 34=34 between objdump and Ghidra is only a comparison of counts, not identity of the sets.

Reused import evidence read by HA: `ev_8ddd41c2b3c9836ba52bb21bc87405ff0afcfacd392bca800aa72c2a5554427d`. Among other things it confirms ClientToScreen `0x6552bc`, ClipCursor `0x6552c0`, GetCursorPos `0x6552c4`, MoveWindow `0x6552c8` and GetClientRect `0x6552cc`. APIs not found by name are negative only within this import evidence, not with regard to ordinal or dynamic imports.

## 8. HA cross-check and disclosure of the procedure

### 8.1 HA commands

- `sha256sum S3.EXE` and `git status --short --branch` – target hash confirmed, Git clean.
- `objdump -D -Mintel --no-show-raw-insn -j .text` for `0x498a80–0x498c50`, `0x45d0c0–0x45d120`, `0x45d2c0–0x45d2f0`, `0x44b5e0–0x44b640`, `0x53ca70–0x53ca90` and `0x533a40–0x533ad9`.
- `xxd -g1 -s 0x297180 -l 64` for ScrollMode/ScrollSpeed and `xxd -g1 -s 0x25a918 -l 16` for the clipper GUID.
- `jq` on `pe-imports-s3exe.json` for the Win32 import names and IAT addresses named in section 7.

Objdump linear sweep and window starts can desynchronise. Direct immediate references do not capture register-indirect, pointer-based or table-based accesses. The large SA census lists were not completely reproduced by HA and apply only as direct immediate hits in the window named in each case.

### 8.2 SA procedure and deviations

- At first the initial report did not use REA despite the expressly chosen REA option. An addendum of the same session then carried out six targeted REA calls without errors. There was no provider error and no retry.
- Three `function` dossiers exceeded the 32768-byte agent budget and were read only as a summary. `--evidence_output` was forbidden; parts of dossiers that were not read are not used as evidence.
- For each REA call only the expressly released variables were set process-locally: `GHIDRA_INSTALL_DIR=$HOME/opt/ghidra/ghidra_12.2_PUBLIC`, `JAVA_HOME=/var/home/linuxbrew/.linuxbrew/Cellar/openjdk/27.0.1.1/libexec` and the associated PATH prefix. No `REA_*` variables, checkpoints unset, no change to the global configuration.
- SA reports no files of its own and, in checks of /tmp, no new REA/Ghidra entries. HA did not independently repeat this /tmp check. Harness tool logs were created automatically and only evaluated by reading.
- The initial report overlapped three WP3 windows to extract metric values not documented before, and disclosed this. A `find` over `.vibe/.config` reported a permission error for `~/.config/searxng`; such data is not used and the search not repeated.
- SA confirmed that neither S3.EXE nor reference or project code was run and that no project files were changed. HA likewise carried out only read-only inspections and target-free provider checks.

The root `STATUS.md` remains untouched. This documentation contains no patch, no generated lifted code, no complete decompiled functions, no raw evidence and no logs. No push and no external publication.

## 9. Handover to WP5 and P0

WP5 should check which of the modes, surface dimensions, DirectDraw calls, HUD/input paths and 640×480 fallbacks identified statically here are actually evidenced in **existing** run-time evidence. Missing run-time data must not be replaced by this static inventory.

For the P0 final matrix the following in particular remain open: minimap code area, right-drag, pitch, viewport/layout semantics, assignment of large regions to modules, use of the clipper, callers of `0x4988d0`, indirect accesses and the WP2/WP3 points already blocked. A minimal patch strategy is justifiable only after WP5 and the express coding gate.
