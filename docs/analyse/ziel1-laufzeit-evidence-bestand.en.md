# WP5 – Inventory and assessment of existing run-time evidence

[Deutsch](ziel1-laufzeit-evidence-bestand.md) · **English**

**Evidence ID:** ZIEL1-WP5-EVIDENCE-001

**Status:** blocked (partial findings available) – The read-only inventory was carried out. Within the expressly named scope of the search, no usable run-time baseline of the original `S3.EXE` was found. That is not a statement of global non-existence. For the later coding gate a run-time reference is therefore missing; a run of the game and new instrumentation have not been released and were not carried out.

**Limit of the statements:** "Observed" here denotes either an actual state observed directly on an existing file or an observation in a committed document that is expressly marked as such. Static REA/Ghidra records, configuration files and documentation of earlier runs are not an API trace of the original `S3.EXE`.

## 1. Framework checked and sources

| Source | Use | Limit |
|---|---|---|
| WP5 subsession `62312265-6551-4614-a72c-820bd6d7d6f8` | Initial bounded inventory search, inline final report and compact addendum | Search areas and what was not searched expressly remain |
| Main agent's cross-check (HA) | Git/hash check, evidence files, committed `EVIDENZREGISTER.md`, targeted registry and `/tmp` check | No repetition of the whole search programme; no run-time recording |
| `s4-native/EVIDENZREGISTER.md` | Only source for the documented front-end run-time values adopted here | The values were not reproduced by HA through new runs; the associated raw logs/frames are missing in the holdings checked |
| Committed docs WP0–WP4 | Static addresses and open questions for the matrix | WP2/WP3 remain blocked; static findings do not become run-time findings |

Git state checked: HEAD `ae0496819ad798830d1fe7fde4d086c86dc3d7a4`, clean, `main...fork/main [voraus 2]` (ahead by 2). Target: `extracted/gog/S3.EXE`, SHA-256 `00a925cfdcfc3349b5d0f3b8a4c312f01b813e363b4464f6f3d6de17804d950b`, confirmed by HA with `sha256sum`.

The local `s4-native/STATUS.md` was read only to clarify sources and is **not** a basis of this document. It is not versioned and is excluded by `.gitignore`; versioned are `EVIDENZREGISTER.md` and `docs/STATUS.md`. The higher-level `STATUS.md` assumed at the beginning does not exist.

## 2. Search areas and limits

| Search area | Scope | Limit of the negative statement |
|---|---|---|
| `evidence/ziel1-widescreen-phase1/` | Complete directory listing, 18 entries including `ghidra-checkpoint/`; JSON files checked by reading with `file`, `head`, `grep` | Only this evidence directory; no general statement about other places where evidence is stored |
| Project `s4-native/` | `find` without `.git`/`target` for run-time/dump extensions; `git ls-files` and `git log --all --name-only`; search for directory names; top level of `target/` | Build cache under `target/` not opened recursively; `.git` objects not read individually, history queried instead |
| Higher-level working folder | Top level and bounded `find` with maxdepth 2/4 and prunes for `extracted/`, `.git`, `target`, `__pycache__`; selected GOG folders listed | The large GOG installer and all shipped game data were not searched recursively |
| `~/.local/share/s3-native/` | HA: maxdepth 1; only two registry files present; only keys relevant to WP5 read | No further `$HOME` area searched; no statement about other user profiles or Wine prefixes |
| `/tmp` | HA: file names up to maxdepth 2 for PPM/trace/dump/ETL and names with `s3play`, `s3-native`, `frame`, `wine` | No hits in this bounded search pattern; no statement of completeness for `/tmp` or the file system |
| The session's own code attachments | HA: directory listing | Empty; no additional attachments |

Both project Wine paths checked explicitly, `s4-native/target/wineprefix` and `s4-native/target/wineprefix-game`, do not exist. Other Wine prefixes were not searched for. `$XDG_RUNTIME_DIR` (`/run/user/1000`) was expressly not searched; some `systemd-private-*` paths under `/tmp` were not readable and were not circumvented.

## 3. Inventory

### 3.1 Original `S3.EXE`

Within the named scope of the search, **no usable run-time traces, frame dumps or API recordings of the original `S3.EXE` were found**. Static analysis records and documentation exist. A storage place that was not searched remains possible.

The actual analysis JSON records in `evidence/ziel1-widescreen-phase1/` relate to the PE artefact with the SHA-256 named above and Ghidra 12.2. The two existing top-level `captures` fields in `function-40c5a2.json` and `xrefs-resolution-string.json` are empty according to the HA `jq` check. `search-resolution.stdout.json` (85 bytes) contains only:

```json
{"code":"PARSE_ERROR","message":"Unknown flag: --evidence_output","retryable":false}
```

This file is a tool/parse finding, not run-time evidence.

Complete evidence IDs verified in the evidence directory:

- `ev_03304a463acc9e37cf9d39edc29e12eea8362537a0076ab624c0678235f45669`
- `ev_13c3e1135b24b438571cb7e8df1f5b991c23a7b2ded04d26af99738b7193df52`
- `ev_5298404ba2dec7e3ba525858b1eaed883e4d2f051e48567566cd37faa5a0df12`
- `ev_62809acd1df63b17c3b8de0f3f719e894860ee3bd5e800df085fdeff5663eb8c`
- `ev_821b2e0f30728b203e3c6523157bd05f5b520af0b7fe07d4c9034eba65bebe7b`
- `ev_8ddd41c2b3c9836ba52bb21bc87405ff0afcfacd392bca800aa72c2a5554427d`
- `ev_97cc8e200c3b23221a01cd747d10bd8fef9848f2592808413f69388cb9d3bc8c`
- `ev_a6ee12df14ff39bc4f04cbda38f64457021be347af9e8f3a6a434f8cb990eb95`
- `ev_f7aa3471d4d50607091d081f25f6156e45fe4778ca41ec169d2d8ff85dfc8d56`

Further records cited in WP2/WP4 are documented there with complete IDs and their respective limits. Whether their files exist, and whether HA opened them independently, is marked in each document; in particular the WP4 `--no-retain` records are not presented as independently opened HA evidence.

### 3.2 Documented front-end observations of the native port

The committed `EVIDENZREGISTER.md` documents earlier local `s3play` observations:

- Monitor list 2560×1440 and 1920×1080; one WQHD run with 74.99 Hz (line 28).
- Filter logs 800×600 → 1600×1200 and 1024×768 → 2048×1536 and 5/5 filter tests (line 36).
- An 800×600 PPM dump with a body of exactly 1,440,000 bytes (line 44).

**Limit:** These are documented observations of the native port, not new HA measurements and not internal values of the original `S3.EXE`. Raw logs and PPM files were not found in the holdings checked. Neither the mode block nor DirectDraw pitch or HUD layout can be derived from filter or texture sizes.

### 3.3 Persisted port configuration

HA and the SA addendum check the keys relevant to WP5 in `~/.local/share/s3-native/registry.txt` and `registry.txt.backup-english`. In both files they are in the section `[HKLM\SOFTWARE\Bluebyte\Siedler3\1.0\General]`, lines 57–59, with type `4` (DWORD) and little-endian hex. Registry values not relevant to WP5 are not reproduced:

| File | Size | SHA-256 | Relevant lines |
|---|---:|---|---|
| `registry.txt` | 2255 bytes | `ad3b6f3e1ab9e1fb16d4bc5d83cea55d2a669efed7eaffd001f517409c6fe2c3` | 57–59 |
| `registry.txt.backup-english` | 2255 bytes | `c2513437944006e2cb72db7b9580dd142f9a6d733beace16b160aa3cfa09e522` | 57–59 |

Both files contain identical raw values at these places:

| Key | Raw record | Derived DWORD value | Limit |
|---|---|---:|---|
| `Resolution` | `4`, `02000000` | 2 when interpreted as little-endian | Persisted port value; no observation of a mode change |
| `ScrollMode` | `4`, `00000000` | 0 | No information on effect or time series |
| `ScrollSpeed` | `4`, `05000000` | 5 | No information on effect or time series |

The numerical values in the table are conversions of the observed raw data. Assigning `Resolution=2` to 1024×768 is only a static WP1/WP3 working hypothesis and not a run-time finding. Nor does the agreement of `ScrollMode=0` and `ScrollSpeed=5` with static constructor defaults prove any effect at run time.

The two files are not byte-identical; the differing key names are `Language` and `LanguagePlus`, whose values are not reproduced here. There are no trace/frame-dump files in the directory. These registry values evidence only a persisted configuration state of the port, not the internal run time of the original EXE.

## 4. Matrix for the WP4 topics

| Topic / static starting point | Existing source | Run-time finding for the original `S3.EXE` | Status / limit |
|---|---|---|---|
| Modes and mode block `0x730f08–0x730f40` | WP1/WP3/WP4, static records | none | **Open**; statically three modes 640×480/800×600/1024×768 with 16 BPP |
| Surfaces/backbuffer including pitch, CreateSurface `0x5bf800 → 0x5bec80` | WP2/WP4 | none | **Open**; `lPitch`, desc version and actual dimensions not recorded |
| SetDisplayMode, EnumDisplayModes, Flip/Present, clipper | WP2/WP4 | none | **Open**; no parameters, HRESULTs, vtable targets or enum lists at run time |
| Resolution change and 640×480 fallbacks `0x497dee/0x497df8`, `0x498c1c` | WP2–WP4 | none | **Open**; triggers and course of changes unknown |
| HUD/layout metrics `0x730f18–0x730f40` | WP3/WP4 | none | **Open**; no assignment to frames and no effect of the metrics |
| Minimap candidate `0x730f28` | WP4 | none | **Open**; largely unclarified even statically |
| Mouse/cursor, ClientToScreen, GetClientRect, ClipCursor | WP4 | none | **Open** for the original EXE; the port's trace switches are only capabilities, not existing recordings |
| Edge scrolling/ScrollMode/ScrollSpeed | WP2–WP4 plus port registry | none for the original EXE | `ScrollMode=0` and `ScrollSpeed=5` are only persisted port values; effect and original behaviour open |
| Right-drag/centring | WP4 | none | **Open**; not positively identified statically |
| Front-end frames/filters of the port | committed `EVIDENZREGISTER.md` | not applicable | Only documented port observations; no baseline of the original EXE |

## 5. Assessment of the baseline and missing evidence

**Within the scope of the search checked there is no reliable run-time baseline of the original `S3.EXE`, neither for 4:3 nor for widescreen.** The documented port observations and the two registry files do not close this gap.

For each original mode 640×480, 800×600 and 1024×768, the following in particular are missing:

- mode-block and config values before/after the mode is set;
- SetDisplayMode/CreateSurface parameters, surface desc including `lPitch`, and HRESULTs;
- EnumDisplayModes result list, Flip/Present return codes and use of the clipper;
- resolution change, triggers of the 640×480 fallback and window/client rectangles;
- assignment of HUD/minimap to frames, and layout metrics;
- cursor positions, ClipCursor rectangles, effective edge/scroll values, and right-drag/centring.

WP5 is thus complete as an inventory, but the missing baseline remains a **blocker for the P0 coding gate**. It is not replaced by static analysis or assumptions.

## 6. Later run-time plan – expressly not released

This section is only a plan. It is **not permission to carry it out**; none of it has been started.

1. **Separate releases:** A later run of the original `S3.EXE` under Wine with API instrumentation and/or `s3play` runs with existing trace switches each need a new express assignment. Creating a Wine prefix must be released separately.
2. **Instrumentation:** For the original EXE, Wine debug channels and/or a logging `ddraw.dll` proxy/IAT hook for SetDisplayMode, CreateSurface, EnumDisplayModes, Flip/Present, clipper, ClipCursor, ClientToScreen, GetClientRect and MoveWindow would come into question. Beforehand, a 4:3 run must be used to check whether the instrumentation changes the behaviour. For the port, existing switches such as `S4_HOST_TRACE`, `S4_INPUT_TRACE`, `S4_FRAME_DUMP`, `S4_FRAME_AT`, `S4_FRAME_SEQ`, `S4_PEEK`, `S4_DUMP` and `S3_RESOLUTION` are to be verified; their presence in the source code does not evidence an existing recording.
3. **Runs and values to record:** One baseline run each in 640×480, 800×600 and 1024×768 with 16 BPP and one run with a mode change, for example 640×480 → 1024×768 → 640×480. Per run: mode block/config, registry reads/writes, API parameters and returns, surface desc including pitch, enum list, flip retries, clip/window rectangles, cursor/edge/scroll values, right-drag and minimap, and frame dumps to assign the HUD. Widescreen only after a separately passed coding gate.
4. **Storage and cleaning up:** Only locally outside the repository or in express git-ignored paths; note the target hash and mode for each recording. Never commit raw logs, screenshots, frame dumps and saved games. Before any publication, clean up raw data after deriving the findings needed; do not change existing saved games. Publication requires a separate assignment.
5. **Criteria for stopping:** Change of behaviour through instrumentation, crash of the game, unexpected desyncs, scope beyond the release, or a request to publish raw data → stop and document the findings. Provider/REA/Ghidra errors in any static preliminary checks → report as blocked, no retry or repair on one's own initiative.

## 7. Central read-only commands

The starting point is the working folder `$HOME/Dokumente/GitHub/Die Siedler III - Linux-Port`.

```sh
git -C "$HOME/Dokumente/GitHub/Die Siedler III - Linux-Port/s4-native" status --short --branch
sha256sum "$HOME/Dokumente/GitHub/Die Siedler III - Linux-Port/extracted/gog/S3.EXE"
ls -la "$HOME/Dokumente/GitHub/Die Siedler III - Linux-Port/evidence/ziel1-widescreen-phase1"
grep -nEi 'Resolution|ScrollMode|ScrollSpeed' "$HOME/.local/share/s3-native/registry.txt"
grep -nEi 'Resolution|ScrollMode|ScrollSpeed' "$HOME/.local/share/s3-native/registry.txt.backup-english"
find /tmp -maxdepth 2 -type f \( -iname '*.ppm' -o -iname '*.trace' -o -iname '*.dmp' -o -iname '*.dump' -o -iname '*.etl' -o -iname '*s3play*' -o -iname '*s3-native*' -o -iname '*frame*' -o -iname '*wine*' \) -print
```

The static objdump/REA work is documented in WP0–WP4 and was not run again for WP5. Negative searches apply only to the patterns and paths named in section 2.

## 8. Procedure and handover to P0

The WP5 subsession reports read-only commands exclusively, no files, no code, no builds/tests, no instrumentation, no REA/Ghidra calls, no environment changes, no background processes and no commit/push. HA carried out independent read-only cross-checks and wrote only session-internal scratchpad notes; project, evidence and user files remained unchanged. The local `s4-native/STATUS.md` was neither changed nor committed.

For P0, besides the missing run-time baseline of the original, the open static points from WP2–WP4 remain: in particular pitch/desc version, minimap, right-drag, viewport/layout semantics, use of the clipper, callers of `0x4988d0`, indirect accesses and the express WP2/WP3 blockers. A minimal patch strategy is justifiable only after a separate assessment of this coding gate.

This document contains no raw logs, screenshots, saved games, binaries, complete traces or decompiled functions. No push and no external publication.
