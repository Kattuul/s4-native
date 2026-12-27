# WP3 – Mode table and size consumers

[Deutsch](ziel1-modustabelle-groessenverbraucher.md) · **English**

**Evidence ID:** ZIEL1-WP3-STATIC-001

**Status:** blocked (partial findings available)

**Limit of the statements:** Static analysis of artefacts, instructions and source code only. Static write instructions are not observed run-time writes. The REA/Ghidra environment was not available in the WP3 subsession and, as required, was not repaired; corresponding xref, byte-search and decompiler coverage is missing.

## 1. Sources and procedure

| Source | Use | Limit |
|---|---|---|
| Target `extracted/gog/S3.EXE` | SHA-256 `00a925cfdcfc3349b5d0f3b8a4c312f01b813e363b4464f6f3d6de17804d950b` | Checked by the main agent (HA) with `sha256sum`; statements apply only to this version |
| **HA** – main agent's cross-check | Read-only `objdump`, `xxd`, `grep`, `sha256sum` and Git calls; commands in section 7 | Targeted spot checks, no complete new analysis |
| **SA** – subsession `ba32e1bc-df0e-4ad9-8275-c7b7abeefc71` | Raw searches, caller lists and objdump windows from the initial report and addendum | Not every SA finding was reproduced by HA; the addendum confirms the blocked status and the four HA corrections |
| **WP1/WP2** | `docs/analyse/ziel1-resolution-registry.md` and `docs/analyse/ziel1-directdraw-scrollmode.md` | Their reservations continue to apply, in particular origin of EDI, assignment of wParam and unknown indirect targets |
| Existing REA evidence | `evidence/ziel1-widescreen-phase1/searchbytes-modetable.json` | Only the byte sequence actually searched for there and its coverage |

WP2 remains documented as blocked without change. The user's newer goal permits sequential continuation but changes neither this status nor the existing limits of the evidence.

## 2. Observed

### 2.1 Parameter block of the active mode and its writers

With `xxd -g4 -c16 -s 0x330ef0 -l 128 S3.EXE` HA read the initial values backed by the file. At VA `0x730f08–0x730f40` they correspond to the first write case named below: mode number `1`, width `640`, height `480`, BPP `16`, copy of the height at `0x730f1c` and further layout values up to `0x730f40`.

| Selector at `0x4c6d70` | Visible values written | HA source / limit |
|---|---|---|
| `0` | `0x730f08=1`, `0x730f0c=640`, `0x730f10=480`, `0x730f14=16`, copy of the height `0x730f1c=480`; further immediate values in `0x730f18–0x730f40` | HA objdump `0x4c6d40–0x4c6f60`, write block `0x4c6d7e–0x4c6e15` |
| `1` | Mode number `2`, width `800`, height `600`, BPP `16`, copy of the height `600`; further immediate/register values in the same field range | HA objdump of the same window, `0x4c6e18–0x4c6eb3` |
| `2` | Mode number `3`, width `1024`, height `768`, BPP `16`, copy of the height `768`; further immediate/register values in the same field range | HA objdump of the same window, `0x4c6eb6–0x4c6f47` |
| others | Jump to `0x4c6f51`, `ret 4` there; no writes to the block in the decoded path | Only this selector decoding; no statement about other code paths |

A second selection window contains three blocks with widths `640`, `800` and `1024`, calls to `0x42ce90` at `0x4c757e`, `0x4c764a` and `0x4c7716` as well as `0x7dfd44=0xfa` at `0x4c7583`, `0x4c764f` and `0x4c771b` respectively.

**Important difference:** The two writers are not identical in all layout fields. In the 640 block `0x4c6dd9` writes the value `5` to `0x730f2c`, whereas `0x4c7546` writes the value `4` there. In the selection function further fields are written depending on registers instead of with the same immediate values. The SA addendum confirmed the deviation with raw bytes and expressly did not classify the paths as identical table entries. Width, height and BPP are equal in the three blocks; the semantic meaning of the other differences is open.

### 2.2 Chain of Resolution, config and arguments

| Observation | HA source | Limit |
|---|---|---|
| `0x4c6d40` sets `ecx=0x7a7af0`, calls `0x49dec0`, pushes EAX as an argument and calls `0x4c6d70`. `0x49dec0` reads `[ecx+0x70]`; `0x49ded0` writes `[ecx+0x70]` from `[esp+4]`. | HA objdump `0x4c6d40–0x4c6f60` and `0x49dec0–0x49dee0` | Static chain from config field `+0x70`; no registry or run-time value observed |
| `0x40b4ac/0x40b4b1` sets `ecx=0x7a7af0` and calls `0x40d700`. | HA objdump `0x40b480–0x40b4c0` | Evidences the use of this object base, not all object identities |
| Accessors: `0x412300` reads `+0x74`, `0x412310` `+0x78`, `0x412320` `+0x7c`, `0x412330` `+0x80`, `0x412340` `+0x84`, `0x412350` `+0x8c`, `0x412360` `+0x90`, `0x412370` `+0x94`. | HA objdump `0x412300–0x412380` | Only these accessor instructions; not every caller's ecx was verified |
| `0x42ca70` reads `0x730f14`, `0x730f10` and `0x730f0c`, pushes `0,0,BPP,height,width` and calls `0x42ce90` at `0x42ca87`. | HA objdump `0x42ca70–0x42ca90` | Roles of width/height/BPP additionally follow from the WP2 derivation from call sites and API signature |

In the constructor `0x40d170` HA confirmed the following written values: `+0x70=0`, `+0x74=3`, `+0x78=0`, `+0x7c=5`, `+0x80=1`, `+0x84=1`, `+0x88=0`, `+0x8c=800`, `+0x90=600`, `+0x94=16`.

**Limit:** That the constructor's `this` equals `0x7a7af0` is not directly proven from the window and is therefore kept only as a derivation. Moreover, the constructor values are not observed run-time defaults.

### 2.3 Consumers of size and config

| Consumer | Observation | Source / limit |
|---|---|---|
| `0x497d50` | Reads the config values `+0x8c/+0x90/+0x94` through `0x412350/0x412360/0x412370` and stores them in object fields `+0x80/+0x84/+0x88`. If the return value of `0x412290` is not `0`, `0x497dee/0x497df8` overwrite only width and height with `640/480`. | HA objdump `0x497d50–0x497e60`; meaning of `0x412290` and further consumers open |
| `0x53ca43–0x53ca70` | Reads `+0x78`, `+0x7c` and `+0x80` in turn; after the second read `shl eax,2` follows. Storage targets are `0x7dfd80`, `0x7acf84` and `0x7acf80`. | HA objdump of the same window; semantic roles and further consumers open |
| Init path | WP2/HA: `0x404e8b–0x404ea8` reads `+0x8c/+0x90/+0x94` through the accessors; `0x404ebd` calls through COM vtable `+0x54`. | Adopted from committed WP2; writers and run-time values still open |
| Presentation context | WP2/HA: `0x42cdad/0x42cdb3` reads `0x730f10` and `0x730f0c`. | Only these places; no complete list of consumers |

### 2.4 ScrollSpeed write branch

With raw objdump from `0x40e17d` and an `xxd` cross-check HA confirmed the storage place `0x40e185` for `+0x7c`. From `0x40e1ab` the visible section reads:

```text
cmp eax, 1
jge 0x40e1c2
cmp eax, 0xa
jle 0x40e1c2
mov DWORD PTR [ecx+0x7c], 5   ; 0x40e1bb
0x40e1c2:
```

The instructions and jump targets are observed. The SA addendum confirmed them with raw bytes and withdrew the earlier designation as a clamp. The control-flow assessment is in section 3; no effect at run time was observed. The ScrollMode path `0x40e0c5–0x40e0d1` is a separate comparison with `{0,1}`, otherwise `0`, already documented in WP2.

### 2.5 EnumDisplayModes callback

In the body `0x5b7810–0x5b7924` HA confirmed:

- copies of `27` dwords each, that is `108` bytes;
- vector base `context+0x5c` and insertion position `context+0x70`;
- return value `1` and `ret 8`;
- no comparison of width, height or BPP in the visible callback body.

The exact version of the 108-byte desc structure is open. The designation "DDSURFACEDESC2" is not derived from the size alone. "No size filter" applies only to this visible body, not to the copy helper `0x5b6c30`, consumers of the vector or other code paths; the SA addendum adopted this clarification.

### 2.6 Limited searches for tables and patterns

| Search | Result | Permissible statement |
|---|---|---|
| Existing REA evidence `ev_f7aa3471d4d50607091d081f25f6156e45fe4778ca41ec169d2d8ff85dfc8d56` | Pattern `20 03 00 00 58 02 00 00 00 04 00 00 00 03 00 00` (800, 600, 1024, 768), `matches=[]`, `complete=true`, `4,120,576` bytes searched | Only this contiguous sequence in the listed loaded ranges; no proof against other table layouts |
| SA raw searches E1–E4 | Aligned dword/word pairs, triples and sequences in both orders for eleven resolutions; the only hit reported is `[640,480,16]` at VA `0x730f0c` | Only the alignments, strides and patterns actually searched for; packed or differently structured tables remain possible |
| SA aspect searches | No hits for the 4:3, 16:9 and 1.6 float/double patterns searched for; single `0.75` and `1.5` floats at `0x65a8c0` without evidenced purpose | Bounded negative finding, no general absence of aspect-ratio calculations |

The SA report rejected an initial unreliable search pipeline and corrected an error in calculating the VA before use. Only the `xxd -g4/-g2` methods with positive controls that were afterwards described as verified are taken into account here. HA did not reproduce all SA raw searches.

## 3. Derived – no run-time observation

| Derivation | Basis | Remaining limit |
|---|---|---|
| The values `640/800/1024`, `480/600/768` and `16` can be interpreted as width, height and BPP. | Places of writing, push order of `0x42ca70` and WP2 derivation from the API signature | No formal confirmation of the prototype or at run time |
| `0x7a7af0` is a centrally used config object base; the constructor `0x40d170` probably belongs to the same object model. | Numerous uses and matching accessor/field structure | Direct equality of the constructor's `this` with `0x7a7af0` not proven |
| In the selector paths concretely decoded there is no fourth mode slot. | `0x405c80` from WP2, `0x4c6d70` and the selection window `0x4c74c0–0x4c7800` | No global absence; the WP1 registry clamp with the EDI reservation and open contexts such as `0x4c6f88` remain to be checked |
| The decoded S3 selector paths make no provision for a 1:1 transfer of the S4 mode-4 approach. | S4 source code describes a fourth slot; only three cases were found in the decoded S3 paths | Only a structural similarity with writable data blocks, limited to a hypothesis; no global absence of a slot and no proof of an S3 patch |
| Under the decoded signed conditions the ScrollSpeed write branch at `0x40e1bb` is unreachable: if `eax>=1`, the first branch jumps to `0x40e1c2`; otherwise `eax<1`, hence also `eax<=10`, and the second branch jumps there too. | Raw objdump and Boolean evaluation of the two comparisons | Derive no effective clamp/default action; intention of the code and any other paths open |
| The differences between `0x4c6d70` and the selection window can mean different layout states or paths. | For example `0x730f2c`: `5` at `0x4c6dd9` versus `4` at `0x4c7546` | Only as an open item to check, no semantic explanation |

## 4. Section of the static data flow

```text
Config base 0x7a7af0 [HA use]
  └─> read +0x70 via 0x49dec0 [HA]
       └─> 0x4c6d40 -> 0x4c6d70(selector) [HA]
            └─> writes 0x730f08–0x730f40 [HA static writers]
                 ├─> 0x42ca70 reads BPP/height/width -> 0x42ce90 [HA]
                 ├─> 0x42cdad/0x42cdb3 reads height/width [WP2/HA]
                 └─> further readers according to SA, completeness open

Config +0x8c/+0x90/+0x94 [HA accessors]
  ├─> init 0x404e8b – 0x404ebd [WP2/HA]
  └─> 0x497d50 -> object +0x80/+0x84/+0x88, conditional 640x480 override [HA]

EnumDisplayModes callback 0x5b7810
  └─> copies 108-byte desc elements into vector context+0x5c [HA]
       └─> exact struct version and further filter paths open
```

This is not a closed run-time call graph and not a draft patch.

## 5. Open points

1. REA/Ghidra-supported xrefs, byte searches and decompiler coverage once the availability of the environment has been clarified separately.
2. Readers of the pitch (`lPitch`) and complete lists of consumers of width/height/BPP.
3. Verification of the `ecx`/object context at further accessor callers.
4. Writers and semantics of the BSS table `0x7acfe0`.
5. Desynchronised region `0x51f6xx` and object identities at `0x410e23`, `0x417d69` and `0x49fbc0`.
6. Context of the comparison `cmp eax,4` at `0x4c6f88` after `call 0x5ff4e0`; no mode-slot semantics derived.
7. Semantics of the layout metrics `0x730f18–0x730f40` and of the difference between the two writers.
8. Intention and actual effect of the ScrollSpeed branch `0x40e1bb`.
9. Init entry before `0x404dc0` and wParam stack assignment `0x45ccc8` from WP1/WP2.
10. Further ScrollMode/ScrollSpeed consumers beyond `0x53ca43`.

## 6. Handover to WP4 – without release of a patch

WP4 should in particular follow the active block `0x730f08–0x730f40`, its layout metrics and the config/object fields named through backbuffer, viewport, camera, HUD, minimap and input. The differences between the writers and the 640x480 override in `0x497d50` are to be recorded as regression risks.

Concrete patch hypotheses from the SA report are not adopted here. Before a minimal patch strategy, WP4, WP5 and the final coding gate are required. The S4 source code remains a reference hypothesis:

- `s3/play/src/main.rs:895` names `(640,480)`, `(800,600)`, `(1024,768)`; `:926` writes `Resolution`.
- `s4/play/src/display.rs:11-14` (as of `6e7a020`, since removed with the Settlers IV program) describes an S4 mode-4 table entry; `:24`, `:27` and `:35` contain S4 modes, widescreen slot and `SIZE_TABLE=0x665b48` for `S4_Main.exe`.
- `s4/host/src/ddraw.rs:30` contains `set_desired_mode`, `:252` a further list of modes and `:300` a 60 Hz assumption.

These source texts prove no behaviour of S3.EXE.

## 7. HA commands, limits of the search and disclosure of the procedure

### 7.1 HA cross-check

All HA calls were read-only:

- `sha256sum S3.EXE` and `git status --short --branch` – hash confirmed, Git clean/synchronous.
- `xxd -g4 -c16 -s 0x330ef0 -l 128 S3.EXE` – static initial values of the mode block.
- `objdump -D -Mintel --no-show-raw-insn -j .text --start-address=... --stop-address=... S3.EXE` for `0x4c6d40–0x4c6f60`, `0x42ca70–0x42ca90`, `0x49dec0–0x49dee0`, `0x412300–0x412380`, `0x40d170–0x40d290`, `0x40b480–0x40b4c0`, `0x497d50–0x497e60`, `0x53ca43–0x53ca70`, `0x5b7810–0x5b7960` and `0x4c6f60–0x4c6fd0`.
- Filtered objdump window `0x4c74c0–0x4c7800` for mode-block accesses and the three `0x42ce90` calls.
- Raw objdump from `0x40e17d` and `xxd -g1 -s 0xe1a0 -l 64` for the ScrollSpeed branch.
- `grep -n` on the source-code places named in section 6.

Objdump linear sweep and window starts can desynchronise. Direct absolute references do not capture register-indirect or data-table-based accesses. BSS/run-time contents cannot be derived from the file.

### 7.2 SA procedure and deviations

- REA/Ghidra was not available in the subsession; the worker changed no environment and repaired nothing. The SA addendum expressly confirmed the blocked status.
- The initial report confirms that neither S3.EXE nor reference or project code was run and that no project files were changed, but discloses shell `for` loops for batching read-only commands despite the wording "no scripts". The addendum, by contrast, reports individual read-only commands without loops, scripts, files or environment changes. Because of the loops the blanket confirmation of the initial report is not adopted as free of contradiction.
- The harness automatically stored tool output that was too large in session log files; the worker itself writes no project documentation.
- The initial faulty SA search pipeline and the corrected VA calculation error are not used as evidence.

The root `STATUS.md` remains untouched. This documentation contains no patch, no generated lifted code, no raw evidence and no logs. No push and no external publication.
