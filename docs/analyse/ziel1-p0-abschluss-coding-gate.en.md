# P0 – Final matrix and coding gate for goal 1

[Deutsch](ziel1-p0-abschluss-coding-gate.md) · **English**

**Evidence ID:** ZIEL1-P0-GATE-001

> **Historical assessment – addendum 2026-12-26:** This document assesses the state of 2026-12-23 (Git state `9231ad1`, section 1). The statements "coding gate not passed" and "widescreen not implemented" refer to that state. The optional widescreen path has since been **implemented and checked at run time** (in `fork/main` through PRs #7/#8): `s3/play/src/main.rs`, `s3/play/src/wide.rs`, `tools/lift_s3.sh`; evidence and limits in `EVIDENZREGISTER.md` → **S3-WIDE**. Details: section 9 (addendum). The matrix in section 2 is a historical snapshot, not a work list.

**Status:**
- **P0 assessment:** completed as a source-based synthesis of the committed WP0–WP5 documents.
- **Technical coding gate:** **not passed – no release for implementation**.
- **Overall goal "widescreen implemented":** **not fulfilled**.

These three statements are to be considered separately. The completed assessment documents the actual state and the missing prerequisites; it is neither a patch nor a confirmation at run time or of acceptance.

**Limit of the statements:** Only a synthesis of existing committed documents and read-only cross-checks by the main agent. No new REA/Ghidra/objdump analyses, no run of the game, no instrumentation and no tests were carried out. Static findings, port source code, persisted port configuration and documented earlier port runs are not a run-time baseline of the original `S3.EXE`.

## 1. State of the sources and framework checked

In the accessible project and scratchpad documents, **no separate verbatim original P0 catalogue of questions** was found. The matrix therefore derives its questions transparently from the following sources:

1. `ROADMAP.md`, goal 1 with "Work packages" and "Acceptance";
2. the question of reference and transferability from WP0;
3. the express questions and open points of the committed WP1–WP5 documents.

No missing catalogue is reconstructed or presented as existing.

| Source | Use | Status/limit |
|---|---|---|
| `docs/analyse/referenz-widescreenfixespack.md` (WP0) | Reference concepts and questions to check | No S3 evidence, no patterns or addresses transferred |
| `docs/analyse/ziel1-resolution-registry.md` (WP1) | Registry, resolution and message path | Partly completed; run-time and stack questions open |
| `docs/analyse/ziel1-directdraw-scrollmode.md` (WP2) | DirectDraw and ScrollMode path | Blocked with partial findings and documented procedural limits |
| `docs/analyse/ziel1-modustabelle-groessenverbraucher.md` (WP3) | Active mode block, writers and size consumers | Blocked with partial findings; REA/Ghidra coverage missing |
| `docs/analyse/ziel1-widescreen-geometrie-hud-eingabe.md` (WP4) | Geometry, HUD, minimap and input | Partly completed; several semantics open |
| `docs/analyse/ziel1-laufzeit-evidence-bestand.md` (WP5) | Existing run-time evidence and limits of the search | Blocked: no run-time baseline of the original found within the bounded scope of the search |
| `ROADMAP.md`, `AGENTS.md`, committed `EVIDENZREGISTER.md` | Acceptance criteria, architectural limits and expressly marked port observations | No new measurements through this synthesis |

Git state checked: HEAD `9231ad198251a1b341010212efa92cfa78075df5`, clean, `main...fork/main [voraus 3]` (ahead by 3). Target artefact: `extracted/gog/S3.EXE`, SHA-256 `00a925cfdcfc3349b5d0f3b8a4c312f01b813e363b4464f6f3d6de17804d950b`, confirmed by the main agent with `sha256sum`. The local, unversioned `s4-native/STATUS.md` was not used as evidence.

## 2. P0 final matrix

Status values: **answered**, **partly answered**, **unresolved-blocked**. "Observed" here means static observation of artefacts or documents, not a new run-time observation.

| # | Initial question and source | Evidenced state | Status | Remaining limit and next evidence |
|---|---|---|---|---|
| 1 | Locate hard-coded 4:3 limits in the S3 code (ROADMAP work package 1) | In the decoded paths `0x405c80`, `0x4c6d70` and `0x4c74c0–0x4c7800`, three modes with 16 BPP are evidenced. Active block `0x730f08–0x730f40`; hard 640×480 places `0x497dee/0x497df8` and MoveWindow `0x498c1c`. | partly answered | No global completeness of slots or accesses; reservations on EDI, `0x4c6f88` and indirect accesses. Complete callers and run-time values needed. |
| 2 | 4:3 limits in the DirectDraw/GDI layer (ROADMAP work package 1) | Dynamic loader `0x5beb90`, COM path `0x5bec00`, SetDisplayMode `+0x54`, CreateSurface `0x5bf800 → 0x5bec80`; GetClientRect `0x498ac4`, ClientToScreen `0x498add`, ClipCursor `0x45d10d/0x45d2e6`, MoveWindow `0x498c1c`. | partly answered | Run-time vtables, `call esi`, `call [[esi+0x5f6f8]]`, pitch, pixel format and desc version open. API instrumentation and static clarification of structures needed. |
| 3 | 4:3 limits in the front end (ROADMAP work package 1) | Port source code `s3/play/src/main.rs:894-926` contains the three modes and writes `Resolution` as a DWORD. | partly answered | That proves only the port, not the original front end or its run-time registry path. Run-time observation of the original is missing. |
| 4 | Does real widescreen show more of the map instead of stretching/cropping? (ROADMAP work package 2/acceptance) | Numerically, `0x730f18 = 0x730f0c − 0x730f24` holds in all three modes; the semantics of viewport and strip are only derived. | unresolved-blocked | Projection, viewport height, map limits and the section actually visible are unknown. Frame comparisons and semantics of the metrics needed. |
| 5 | Anchoring of HUD, menus, cursor and mouse coordinates (ROADMAP work package 2) | Layout metrics `0x730f18–0x730f40`, `<CENTER>` candidates, ClipCursor 1×1 RECT and ClientToScreen/GetClientRect are inventoried. | unresolved-blocked | HUD anchoring, resetting of the cursor, DirectInput details and data flows of the rectangles open. Frame and input recordings needed. |
| 6 | 4:3 as default/regression, widescreen step by step and optional (ROADMAP work package 3) | Three original modes and regression criteria are documented; static config defaults and persisted port values are shown separately. | partly answered | No optional widescreen path is implemented or verified at run time. Constructor's `this`, effect of the defaults and `Resolution=2` mapping remain open. *(As of 2026-12-23 – superseded in the meantime: widescreen path implemented and checked at run time, see section 9.)* |
| 7 | Connect window, full-screen, monitor and refresh-rate logic with the render format (ROADMAP work package 4) | Original: SetCooperativeLevel `+0x50` with `0x13` at `0x404e43` and mode filter `0x42ce90` statically visible. Port: monitors/74.99 Hz/VSync request documented only in the committed `EVIDENZREGISTER.md`. | unresolved-blocked | No run-time data of the original on cooperative level, window/monitor changes or Hz. Port logs prove neither an effect of VSync nor frame pacing. |
| 8 | Traceable derivation of limits changed later (ROADMAP acceptance) | The actual limits are largely inventoried statically; there is no released change. | unresolved-blocked | Only a baseline and clarified semantics permit deriving changed limits. Currently no patch strategy. *(As of 2026-12-23 – superseded, see section 9.)* |
| 9 | Correct input across the whole visible area and readable HUD (ROADMAP acceptance) | ClipCursor, ClientToScreen, delta and edge candidates are known; right-drag is not positively identified. | unresolved-blocked | Right-drag, absolute position mapping and delta mapping, edge semantics and readability of the HUD have not been checked at run time. |
| 10 | No stretching/cropping as a substitute (ROADMAP acceptance/non-goal) | Laid down bindingly as an architectural principle in `ROADMAP.md` and `AGENTS.md`; according to `EVIDENZREGISTER.md` port filters create no widescreen. | answered | Only the principle is answered. Actual acceptance of the picture remains open in rows 4 and 11. |
| 11 | 4:3/widescreen tests including loading saved games (ROADMAP acceptance) | WP4 section 6 defines regression and later test criteria; save/pathing regions are only approximations from asserts. | unresolved-blocked | No tests run, no baseline and no proof of the original's behaviour in loading saved games. Tests run after a later released patch needed. |
| 12 | Registry/resolution path and assignment of modes (WP1) | Literal building blocks statically give `Software\Bluebyte\Siedler3\1.0\General`; read/write path, clamp and selectors 0/1/2 are partly decoded. Direct call `0x45ccc8 → 0x405c80` is evidenced. | partly answered | Run-time path/handle/`lpType`/value/default, final value name, origin of EDI and semantic assignment of `wParam` open. |
| 13 | DirectDraw/ScrollMode path (WP2) | ScrollMode `0x6971a0`, field `+0x78`, effective clamp to `{0,1}`; ScrollSpeed `+0x7c`, default 5 and unreachable branch `0x40e1bb` are documented statically. | unresolved-blocked | WP2 remains blocked; run-time consumers, object contexts and complete evidence coverage are missing. |
| 14 | Mode table/active mode block/size consumers (WP3) | Active block `0x730f08–0x730f40`, config chain and consumers are identified. Two writers are not identical, among other things `0x730f2c`: `5` at `0x4c6dd9` versus `4` at `0x4c7546`. | partly answered | WP3 remains blocked; layout semantics, difference between writers, pitch, BSS writers, desync region and object identities open. |
| 15 | Transferability of S4 mode 4 and WidescreenFixesPack (WP0/WP3) | At most the structural pattern "sizes in writable data" is transferable. No fourth slot is evidenced in the decoded S3 paths; S4 source code remains a reference hypothesis. | partly answered | Derive no global absence of a slot and no effect on S3 from S4/WidescreenFixesPack. S3's own static and run-time evidence needed. |
| 16 | Geometry/HUD/input/minimap/right-drag/pitch/layout (WP4) | WP4 supplies inventories of metrics, accessors, IAT and approximate modules as well as the clipper GUID `0x65a918`. | unresolved-blocked | Minimap, right-drag, pitch, viewport height, use of the clipper, callers of `0x4988d0`, assignment to modules and indirect accesses open. |
| 17 | Existing run-time baseline of the original `S3.EXE` (WP5) | Within the expressly bounded scope of the search, no usable traces, frame dumps or API recordings of the original were found. Port observations and port registry are documented separately. | unresolved-blocked | No statement of global non-existence. An instrumented run, to be released separately, with the minimum data named in section 5 is required. |

## 3. Coding-gate decision

**CODING GATE: NOT PASSED – NOT RELEASED FOR IMPLEMENTATION.**

Two independent groups of blockers prevent a responsible derivation of a patch:

1. **Missing run-time baseline of the original (WP5):** For no original mode are there courses of mode block/config, DirectDraw parameters and HRESULTs, surface pitch, enum lists, window/cursor rectangles, HUD/minimap frames or input/scroll values. Both the derivation of changed limits and a measurable 4:3 regression are therefore missing.
2. **Unclarified static semantics and evidence coverage (WP2–WP4):** In particular layout metrics, the difference between the mode writers, viewport/HUD/minimap/right-drag/pitch and indirect run-time targets are open. WP2 and WP3 additionally remain expressly documented as blocked.

On this basis a patch would be an unproven assumption with a risk of regression for presentation, game logic, guest coordinates and saved games. The architectural rules, by contrast, demand that game logic/guest coordinates/saved games be preserved, and real widescreen instead of stretching or cropping.

## 4. Proven prerequisites and their limits

| # | Existing proof | Limit |
|---|---|---|
| V1 | Target artefact and SHA-256 have been verified repeatedly. | The hash confirms identity, not behaviour. |
| V2 | Three modes 640×480, 800×600 and 1024×768 with 16 BPP are evidenced in the decoded selector paths. | No global completeness of all indirect paths. |
| V3 | Active mode block `0x730f08–0x730f40` and two writers with documented differences are inventoried. | Semantics and run-time effect of the fields open. |
| V4 | Config base `0x7a7af0`, accessors and static constructor values are documented. | Identity of the constructor's `this` only derived; run-time defaults open. |
| V5 | Two hard 640×480 paths are located: `0x497dee/0x497df8` and MoveWindow `0x498c1c`. | Triggers, origin of hwnd and callers of `0x4988d0` open. |
| V6 | Basic DirectDraw paths and observed vtable offsets are statically visible. | Offsets/interface names are derivations from the API; run-time vtables unknown. |
| V7 | The direct call `0x45ccc8 → 0x405c80` is evidenced. | The semantic chain `wParam → selector` is not closed. |
| V8 | Regression and later acceptance criteria are defined in WP4. | Criteria are not tests that have been run. |
| V9 | WP5 has inventoried existing evidence and limits of the search. | The negative finding is bounded and does not replace a new baseline. |

## 5. Blockers, semantics to clarify and next evidence needed

| # | Blocker / open question | Clarification required |
|---|---|---|
| B1 | Run-time baseline of the original for all three modes and mode changes | Instrumented run, to be released separately, according to WP5 section 6. |
| B2 | Layout/viewport metrics `0x730f18–0x730f40` and difference between the two mode writers | Clarify field semantics, viewport height, right-hand strip and path-specific values statically and on the basis of frames. |
| B3 | Minimap code area and size consumers | Do not treat `0x730f28` as the minimap prematurely; identify code, rectangle and centring on click. |
| B4 | Right-drag and centring | Clarify button decoding, `FUN_0045ce10`, `0x590c80`/`0x5199e0` and run-time behaviour. |
| B5 | Pitch/`lPitch`, desc version, pixel format and backbuffer identity | Clarify the CreateSurface/surface chain and the actual run-time desc. |
| B6 | Use of the clipper and source of the clip rect | Do not treat the occurrence of the GUID as use; observe the COM run-time path and rectangles. |
| B7 | Indirect calls, COM vtables and enum filtering | Clarify `call esi`, `call [[esi+0x5f6f8]]`, run-time interfaces and filters in callback helper functions/vector consumers. |
| B8 | Registry and message path | Close run-time path/handle/type/value/default, value name after string helpers, origin of EDI/ESI and receiver stack offset/`wParam`. |
| B9 | ScrollMode/ScrollSpeed consumers and branch `0x40e1bb` | Clarify further consumers and actual effect; derive no clamp from the unreachable branch. |
| B10 | Desync/object and initialisation questions | Clarify `0x51f6xx`, `0x410e23`, `0x417d69`, `0x49fbc0`, BSS `0x7acfe0`, `cmp eax,4` at `0x4c6f88` and init entry before `0x404dc0`. |
| B11 | Mouse, cursor and edge details | Check the DirectInput path, resetting of the cursor, GetSystemMetrics metric, rect data flows and keyboard/edge scrolling semantically and at run time. |
| B12 | Coverage of modules and accesses | Verify approximations from asserts for large code regions; establish complete caller, indirect-call and `ecx`/object-context coverage. |
| B13 | Evidence coverage WP2–WP4 | Transparently make up for missing REA/Ghidra coverage and records that were only reported by SA or not retained (`--no-retain`); do not smooth over past procedural deviations afterwards. |
| B14 | Transferability of S4/reference and slot coverage | Use no reference assumption as an S3 finding; check decoded and indirect paths completely. |

### Run-time proof to be released separately

An instrumented run of the game **has not been released and was not carried out**. Before a new gate decision at least the following proofs are required:

- one run each in 640×480, 800×600 and 1024×768 with 16 BPP and one run with a mode change;
- mode block/config values and registry reads/writes before and after the mode is set;
- SetDisplayMode/CreateSurface parameters, HRESULTs, surface desc including `lPitch`, EnumDisplayModes list and Flip/Present return codes;
- clipper, ClipCursor, ClientToScreen, GetClientRect and MoveWindow rectangles;
- cursor, edge/scroll, right-drag/centring values and frame dumps to assign HUD/minimap;
- triggers of both 640×480 fallbacks.

Storage only locally and expressly released, target hash/mode for each recording, no raw logs/screenshots/frame dumps/saved games in the commit, cleaning up before any publication, and stopping on a change of behaviour, crash, desync or exceeding of the scope. Creating a Wine prefix and any instrumentation need express releases of their own.

## 6. Regression and acceptance criteria

These are criteria, **not tests that have been run**.

**Before a later patch:**
- An instrumented baseline for all three original modes and one mode change is available.
- The actual 4:3 state including path-specific values of the mode writers is documented as a reference.

**After a later released patch:**
- All three original modes remain selectable and stable; mode block values correspond to the original values for each execution path, including documented differences between writers.
- No 640×480 fallback outside the original fallback path; HUD/menus stay pixel-identical in 4:3.
- Mouse deltas, ClipCursor, cursor mapping, edge thresholds, ScrollMode/ScrollSpeed and centring stay unchanged.
- Existing saved games can be loaded identically; game logic, guest coordinates and contents of saves stay unchanged.
- In widescreen the visible section of the map grows horizontally without stretching or cropping; HUD, menus, minimap, cursor, edge scrolling and centring fulfil the WP4 criteria.
- Switching back to 4:3 without a restart and saved-game compatibility in both directions are to be checked.
- Checked automatically, checked by hand and not checked are reported separately.

## 7. No patch strategy and next step

**No patch bytes, no fourth mode and no concrete code change** are derived or sketched. S4 source code and WidescreenFixesPack remain reference hypotheses.

The next steps are exclusively later work packages to be released separately: first clarify the required static semantics and evidence gaps in sequence and decide separately on the instrumented run-time proof. Only then does a new coding gate make sense. A minimal patch strategy becomes justifiable only after the gate has been passed.

## 8. Procedure and disclosure

- P0 subsession `a07b5faa-9b7a-4acc-9574-b8b4a7acbc66`: read-only synthesis of the committed documents, inline final report.
- Main agent's cross-check: `ROADMAP.md`, `AGENTS.md`, WP0–WP5, `EVIDENZREGISTER.md` and concrete places in the registry/DirectDraw/port source code cross-checked by reading. In doing so, status assignments were made more precise, statements on slots/front end that went too far were limited and editorial errors were not adopted.
- No new REA/Ghidra/objdump analyses, no game/project/reference code, no builds/tests/helper scripts, no instrumentation, no environment changes, no background processes and no further sessions by the P0 subsession.
- The subsession reports no file changes, commits or pushes. The main agent wrote only session-internal scratchpad notes; project, evidence and user files remained unchanged until a separate release of the documentation.
- Complete REA evidence IDs and their limits are in the WP documents cited. This document contains no raw evidence, logs, binaries, saved games, screenshots, complete traces or decompiled functions.
- No push and no external publication.

## 9. Addendum (2026-12-26): comparison with the widescreen path implemented in the meantime

Occasion: review comment (Codex, PR #21, P2) on matrix row 6. This addendum compares the document with the current state of the repository without rewriting the historical assessment of 2026-12-23.

**Implemented since (merged into `fork/main` through PRs #7/#8):**
- Optional widescreen path `--resolution 1072x600`/`1280x720`: mode selection in `s3/play/src/main.rs` (around lines 1170–1184), sizes and guest-memory slots in `s3/play/src/wide.rs` (`SLOTS`, `SIZES`, `slots()`), lift interventions `--imm-from`/`--min-from`/`--add-const` in `tools/lift_s3.sh`. Without widescreen the slots hold the original constants – the original behaviour stays the default.
- Run-time evidence and limits: `EVIDENZREGISTER.md` → **S3-WIDE** (2026-12-23, Bazzite): confirmed regression runs (4:3 memory dumps equal; widescreen 10 repetitions of the click sequence that had previously aborted and 2 runs of 640 s each without an abort; map view pixel-identical after camera jumps), observed by hand (selection frame, placing buildings, saving/loading, sound). Limits there: only 1072×600 checked, campaign/multiplayer/movies unchecked, F3 without function in widescreen, 1920×1080 would exceed the 130×130 tile grid.

**Limits from this P0 assessment that continue to apply:**
- The missing instrumented **run-time baseline of the original** `S3.EXE` under Windows/Wine (WP5, blocker B1) remains; the run-time evidence of the port does not replace it.
- Matrix (section 2) and gate (section 3) describe the state of the analysis on 2026-12-23. They are **not** to be understood as a work list for implementing existing functions (widescreen) anew or repeating checks already carried out.
