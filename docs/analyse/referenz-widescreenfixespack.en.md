# Reference analysis of WidescreenFixesPack (goal 1, WP0)

[Deutsch](referenz-widescreenfixespack.md) · **English**

**Evidence ID:** ZIEL1-WP0-REF-001

**Limit of the statements:** Static reference analysis only. This note is not evidence of the behaviour of S3.EXE and not run-time proof.

## 1. State examined and method

| Item | Finding | Source / observation | Limit |
|---|---|---|---|
| Repository | ThirteenAG/WidescreenFixesPack | https://github.com/ThirteenAG/WidescreenFixesPack | Snapshot; no clone |
| Branch | master | Read-only call `list_commits` with `sha=master` on 2026-12-22 (UTC) | Later changes to HEAD are not ruled out |
| Commit | 817068c30401ef1337c060077466e3f3b01c4e3a | https://github.com/ThirteenAG/WidescreenFixesPack/commit/817068c30401ef1337c060077466e3f3b01c4e3a | All file/line references apply only to this SHA |
| Retrieval | 2026-12-22 UTC; subagent queries 10:33:20–10:35:46 UTC, main agent's cross-check on the same day | Logged read-only connector calls | No continuous monitoring of the repository |
| Method | Read-only GitHub functions exclusively, in particular `list_commits`, `get_file_contents` and `search_code`; main agent's spot check with `list_commits` and `get_file_contents` | Own observation of how WP0 was carried out | No builds, tests, scripts for running code, clones, installations or run-time instrumentation |

## 2. Observed at the pinned commit

| Area | Observation | Source | Limit of coverage |
|---|---|---|---|
| Purpose and structure | The repository bundles game-specific plugins that improve widescreen support, and further fixes. Shared includes/shared components, game-specific `source/` directories, `data/` and external submodules are visibly separate. | [readme.md, ll. 42–67](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/readme.md#L42-L67), [.gitmodules, ll. 1–27](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/.gitmodules#L1-L27), [source/](https://github.com/ThirteenAG/WidescreenFixesPack/tree/817068c30401ef1337c060077466e3f3b01c4e3a/source), [includes/](https://github.com/ThirteenAG/WidescreenFixesPack/tree/817068c30401ef1337c060077466e3f3b01c4e3a/includes) | Top-level structure and selected files; no complete detailed analysis of all game plugins |
| Resolution detection and enumeration | `GetDesktopRes` takes DPI-aware physical pixels into account and has a 640×480 fallback. `GetDesktopDisplayMode` and `GetResolutionsList` use `EnumDisplaySettingsW`; the list filters out below 640×480 or below 16 bpp and adds a desktop mode if the list is empty. | [includes/stdafx.cpp, ll. 182–230](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/includes/stdafx.cpp#L182-L230) | Static Windows-specific source code, related mainly to the primary monitor; no proof for S3 or for run-time behaviour |
| Aspect ratio, FOV and HUD | Shared helper functions calculate FOV adjustments, widescreen offsets and HUD aspect clamping. The GTA3 example distinguishes menu and 3D aspect as well as ratio-based and pixel-based HUD settings. | [includes/stdafx.cpp, ll. 64–154](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/includes/stdafx.cpp#L64-L154), [Draw.ixx, ll. 160–179](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/source/GTA3.FusionFix/Draw.ixx#L160-L179) | Example and mathematics are game-specific; transferability to the S3 HUD or S3 camera not proven |
| Forcing the resolution | The GTA3 example writes the width into a game-specific game structure, updates the menu aspect and triggers an event on layout changes. | [Draw.ixx, ll. 202–204](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/source/GTA3.FusionFix/Draw.ixx#L202-L204) and [ll. 221–223](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/source/GTA3.FusionFix/Draw.ixx#L221-L223) | GTA3-specific structure and addresses; no statement on S3 addresses or structures |
| Configuration | `settings.json` describes plugin metadata, settings pages and suggestions; `FixSettings.hpp` reads values with a fallback. | [settings.json, ll. 1–21](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/source/GTA3.FusionFix/settings.json#L1-L21) and [ll. 53–70](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/source/GTA3.FusionFix/settings.json#L53-L70), [FixSettings.hpp, ll. 6–23](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/source/GTA3.FusionFix/FixSettings.hpp#L6-L23) | Only the GTA3 example and selected shared places; details of all `.cfg` and INI variants open |
| Patterns and memory accesses | The example uses alternative patterns for different versions of the exe. Shared headers encapsulate address resolution, memory accesses and IAT hooks. | [dllmain.cpp, ll. 51–68](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/source/GTA3.FusionFix/dllmain.cpp#L51-L68), [gameref.hpp, ll. 12–70](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/includes/gameref.hpp#L12-L70), [raw_mem.hpp, ll. 8–38](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/includes/raw_mem.hpp#L8-L38), [iathook.hpp, ll. 11–45](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/includes/iathook.hpp#L11-L45) | No pattern bytes taken over; submodule implementations not examined; no run-time match proven |
| Events and mod conflicts | Shared event helpers and a conflict check for older WidescreenFixes exist. | [includes/stdafx.cpp, ll. 3–62](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/includes/stdafx.cpp#L3-L62), [WidescreenFixConflict.hpp, ll. 8–63](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/source/Shared/WidescreenFixConflict.hpp#L8-L63) | Selected places of the implementation; no complete event or compatibility matrix |

## 3. Licence and limits of adoption

- **Observed:** The file `license` contains the GPL-3.0 text; `contributing.md` contains the Fusion Fix Contributor License Agreement for contributions. Sources: [license, ll. 1–4](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/license#L1-L4), [contributing.md, ll. 5–19](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/contributing.md#L5-L19).
- **Derived:** Any later adoption of code requires a separate licence review; GPL code can bring copyleft obligations. WP0 takes over neither code nor pattern bytes.
- **Classification:** The CLA governs rights to contributions towards the upstream. No additional downstream restriction on adoption is derived from it here; its concrete legal reach remains open.
- **Open:** Licences and implementations of the submodules referenced in `.gitmodules` were not checked. This note is not legal advice.

## 4. Derived hypotheses for S3 – not findings about S3

| Reference concept | Possible later question to check | Risk / limit |
|---|---|---|
| Mode enumeration, filter and fallback | How are modes actually enumerated, selected, stored and replaced on errors in S3? | WP1 must evidence this independently on S3.EXE; Windows/DirectDraw differences |
| Aspect/HUD helper functions | Which S3 sizes, HUD anchors and visible map sections are to be checked later? | Do not adopt an FOV or offset formula without S3's own geometry; WP4 remains necessary |
| Declarative configuration with fallback | What configuration and default semantics actually exist in S3? | Derive no registry or file assumptions from the reference |
| Alternative patterns per exe version | Would a future S3 change have to be secured by version? | No S3 pattern exists yet; transfer no addresses or bytes |

## 5. Open points and limits of the search

- S3.EXE was not examined in WP0; any transferability to S3 is open.
- `external/*` and the submodule repositories were not analysed for content or licences.
- The selection of details concentrated on shared files and `source/GTA3.FusionFix`; other game plugins were not read completely.
- The GitHub code search covered only the indexed default branch; file-based reading covered only paths retrieved explicitly.
- Reading patterns or hooks statically proves neither run-time matches nor effectiveness.
- The active upstream HEAD can change; the SHA pinned above remains decisive.

## 6. Effect on WP1

WP1 receives only a catalogue of questions and concepts for comparison: mode enumeration, default/fallback behaviour, persistence of the configuration and handling of versions. Registry path, value type, calling conventions, mode values and the further use of the resolution must be clarified from S3's own evidence. No statement about the S3 registry or modes follows from WP0.

## 7. Main agent's cross-check

On 2026-12-22 (UTC), read-only calls `list_commits` for `master` and `get_file_contents` at the pinned SHA confirmed the HEAD, the licence/CLA files, the README and spot checks of the lines named above in `stdafx.cpp`, `Draw.ixx`, `dllmain.cpp` and `FixSettings.hpp`. The classification of the CLA was made more precise than in the subagent's report. The project's Git status was still clean after the subagent's work.
