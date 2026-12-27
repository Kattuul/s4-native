# WP2 – DirectDraw and ScrollMode path

[Deutsch](ziel1-directdraw-scrollmode.md) · **English**

**Evidence ID:** ZIEL1-WP2-STATIC-001

**Status:** blocked (partial findings available)

**Limit of the statements:** Static analysis of artefacts, instructions and metadata only. "Observed" here means an observation on the artefact, on existing evidence or on Ghidra metadata, not a run-time observation. The identity of the actual framebuffer and several indirect call targets are not completely resolved.

## 1. State of the procedure and sources

The subagent reported "partly completed". In accordance with the express project rule for model-provider, REA and Ghidra errors, the main agent classifies WP2 as **blocked**: the subagent disclosed an initial REA `provider_unavailable`, subsequent process-local environment changes, a short-lived temporary file and a contradictory use of Python. The existing partial findings are documented with these limits; no release for WP3 or a patch follows from them. Details are in section 8.

| Source | Use | Limit |
|---|---|---|
| Target `extracted/gog/S3.EXE` | SHA-256 `00a925cfdcfc3349b5d0f3b8a4c312f01b813e363b4464f6f3d6de17804d950b` | Hash checked again by the main agent with `sha256sum`; statements apply only to this version |
| **HA** – main agent's cross-check | Read-only `objdump`, `jq`, `xxd`, `sha256sum` and Git calls; windows and results in section 8 | Spot checks, no complete new analysis and no run-time observation |
| **SA** – subagent report `wp2-directdraw`, turn 2 | Further objdump windows, greps, raw scans and five new REA evidence IDs | The new REA records and the claimed turn chronology were not independently opened or proven by the main agent |
| **WP1** | `docs/analyse/ziel1-resolution-registry.md`, commit `7ba513004a771f8ae97c66bf26f4c5681f505d95`, and existing local evidence | Limits adopted from WP1 continue to apply |
| Existing evidence | `evidence/ziel1-widescreen-phase1/search-scrollmode.json`, `search-directdraw.json`, `pe-imports-s3exe.json` | Read locally; raw evidence is not committed |

### New REA evidence IDs reported by SA

| Evidence ID | Reported subject | Main agent's limit |
|---|---|---|
| `ev_b545adfb200c2ba86c8af4bd95276ce70c1c5418c41f8b50c9b36f6d65ef49dc` | `inspect_native_instruction 0x6971a0`; one reported DATA reference from `0x40c642` | ID and reference coverage adopted from SA only; the push at `0x40c642` was confirmed with HA objdump |
| `ev_4deb3e05b501cdcc8eb1761a19aa7d907e2835bcaa98bbf532a576223aa0d477` | Procedure `0x405c80`; incoming call from `0x45ccc8` | ID from SA only; instruction window and WP1 call evidence shown separately |
| `ev_abc5f5b5f90eb52554f2c83a807481c671f8fc8cd1dc012d46902b5fb13bbb53` | Procedure `0x5bec00` and reported callers/data references | ID and complete xref coverage from SA only |
| `ev_68b2f3f1f41a1c8df3ec659b0fddedece7f34eaa94e725c99f4346bc18d5d409` | Procedure `0x5beb90`; incoming call from `0x5b6ee0` | ID and xref coverage from SA only |
| `ev_f0a20015a72bea153f8aa83b4eb4bfc29485a28ebbca7a2a8f9f85749aa92eb3` | `0x40dfef` in procedure `0x40d700` | ID and assignment to the procedure from SA only |

Reused WP1 IDs are in particular `ev_97cc8e200c3b23221a01cd747d10bd8fef9848f2592808413f69388cb9d3bc8c` (ScrollMode string), `ev_13c3e1135b24b438571cb7e8df1f5b991c23a7b2ded04d26af99738b7193df52` (DirectDraw string inventory), `ev_8ddd41c2b3c9836ba52bb21bc87405ff0afcfacd392bca800aa72c2a5554427d` (PE imports) as well as `ev_f605a0b5bf3e03a81e1e22ca9a91a8d307774f72e69557e16f14f0181c1563b2` and `ev_bd458306c70bafb12301f3c3520b99c27723bf97b49318bb84aae9c08a011f5e` (call `0x45ccc8` to `0x405c80`).

## 2. Observed

### 2.1 ScrollMode

| Observation | Source | Limit |
|---|---|---|
| `ScrollMode` is at `0x6971a0`; SA reports exactly one Ghidra DATA reference from `0x40c642`. HA confirms `push 0x6971a0` there. | WP1 `ev_97cc8e200c3b23221a01cd747d10bd8fef9848f2592808413f69388cb9d3bc8c`; SA `ev_b545adfb200c2ba86c8af4bd95276ce70c1c5418c41f8b50c9b36f6d65ef49dc`; HA objdump `0x40c640–0x40c690` | The uniqueness applies only to the Ghidra reference-manager coverage reported by SA, not to indirect accesses |
| Constructor region `0x40c640`: `push -1`, `push 0x6971a0`, `mov ecx,0x7a7e28`, `call 0x401a10`, `ret`; in addition `call 0x61e812` at `0x40c665` and `jmp 0x401b60` at `0x40c675` are visible. | HA objdump `0x40c640–0x40c690` | Only this code area; meaning of the two further calls, callers and run-time lifetime open |
| SA assigns `0x40dfef` to procedure `0x40d700`. HA confirms, in the read path, `call 0x617c40` at `0x40e094` and `mov [ecx+0x78],eax` at `0x40e09c`. | SA `ev_f0a20015a72bea153f8aa83b4eb4bfc29485a28ebbca7a2a8f9f85749aa92eb3`; HA objdump `0x40e090–0x40e0d8` | Complete function boundaries, key handle, `lpType` and run-time value open |
| At `0x40e0c2–0x40e0d1` the stored value is loaded; values not equal to `0` and not equal to `1` are set to `0`. | HA objdump `0x40e090–0x40e0d8` | Only this clamp path; no run-time observation |

### 2.2 DirectDraw creation and dynamic resolution

| Observation | Source | Limit |
|---|---|---|
| The existing PE import evidence reports `coverage.status=complete`, eight DLLs, 219 imports and no delay imports. HA read the DLL names `_INMM.dll`, `KERNEL32.dll`, `USER32.dll`, `GDI32.dll`, `ole32.dll`, `ADVAPI32.dll`, `SHELL32.dll` and `RPCRT4.dll`; `ddraw.dll`, `dinput.dll` and `dsound.dll` are not contained in it. | WP1/SA `ev_8ddd41c2b3c9836ba52bb21bc87405ff0afcfacd392bca800aa72c2a5554427d`; HA `jq` on `pe-imports-s3exe.json` | Only the static PE import directory; no statement about dynamic loading at run time |
| HA confirms the IAT assignments `LoadLibraryA=0x65519c`, `GetProcAddress=0x6551b4`, `CoCreateInstance=0x655384`, `Sleep=0x6550dc` and `SendMessageA=0x6552f4`. | HA `jq` on `ev_8ddd41c2b3c9836ba52bb21bc87405ff0afcfacd392bca800aa72c2a5554427d` | Import names and addresses, no targets actually bound at run time |
| Function `0x5beb90`: `LoadLibraryA(0x7a00a8)` at `0x5beb99`, `GetProcAddress(esi,0x7a0068)` at `0x5bebbc`, then `call esi` at `0x5bebe3` with two values passed on from the stack; `ret 8` at `0x5bebf4`. The existing strings are `ddraw.dll` and `DirectDrawEnumerateA`. | HA objdump `0x5beb90–0x5bec50`; HA `xxd -g1 -l 96 -s 0x3a0060 S3.EXE`; WP1 `ev_13c3e1135b24b438571cb7e8df1f5b991c23a7b2ded04d26af99738b7193df52` | Run-time target of `call esi` and exact passing of arguments to `DirectDrawEnumerateA` open |
| Function `0x5bec00`: `CoCreateInstance(0x65a908,0,7,0x65a938,&[this+4])` at `0x5bec16`, then an indirect call through `[obj]+0x48` at `0x5bec33`; `ret 4`. | HA objdump `0x5beb90–0x5bec50` | Run-time success, interface object and actual vtable target open |
| HA read 192 bytes from file offset `0x25a900`, including the bytes at VA `0x65a908`, `0x65a938` and `0x65a978`. | HA `xxd -g1 -l 192 -s 0x25a900 S3.EXE` | Raw bytes only; the GUID names are derived only in section 3 |
| For `DirectDrawCreate`, SA reports a raw scan of the whole file in both spellings and UTF-16 without a hit. | SA report only, section 2.4 of its draft | Bounded negative finding only for these byte searches; strings constructed at run time remain possible. HA did not repeat this scan |

### 2.3 Mode and surface wrappers

All following calls are statically observed indirect calls. The assignment to DirectDraw methods is marked as a derivation in section 3; run-time vtable contents are unknown.

| Function | Observed path | Source / limit |
|---|---|---|
| `0x405c80` | Selector from `[ESP+4]`; selector `0/1/2` chooses the immediate pairs `480,640` / `600,800` / `768,1024` in this push order; additionally `0x10`, two zeros and object pushes; call through `[Vtable+0x54]`; `ret 4` | HA objdump `0x405c80–0x405d10`; SA `ev_4deb3e05b501cdcc8eb1761a19aa7d907e2835bcaa98bbf532a576223aa0d477`; no formal prototype or run-time confirmation |
| `0x5bed10` | Four stack arguments are passed through; call through `[Vtable+0x20]`; name string `0x7a0124`; `ret 0x10` | HA objdump `0x5bed10–0x5bed70` |
| `0x5bed50` | Call through `[Vtable+0x4c]`; name string `0x7a0144`; `ret` | HA objdump `0x5bed10–0x5bed70` |
| `0x5bed70` | Output area of 27 dwords zeroed, first dword `0x6c`; call through `[Vtable+0x30]`; name string `0x7a0168`; `ret 4` | HA objdump `0x5bed70–0x5bedb0` |
| `0x5bee00` | Two stack arguments passed through; call through `[Vtable+0x58]`; name string `0x7a01a8`; `ret 8` | HA objdump `0x5bee00–0x5bee40` |
| `0x5bec80` | Call through `[Vtable+0x18]`; then QueryInterface through vtable `+0` with `0x65a978`; comparison with `0x80004002`; visible return values `1` and `3`; `ret 8` | HA objdump `0x5bec80–0x5bed10`; exact struct/interface version open |
| `0x5bf740` | Indirect surface call through `+0x2c` after indexed object addressing; the special value `0x8876021c` is not passed to the general error handler | HA objdump `0x5bf710–0x5bf780`; indexed addressing not completely resolved to an object model |
| `0x5bedb0` | SA reports a call through `+0x2c`, two output structures with `dwSize=0x13c` and name string `0x7a0188` | SA objdump only; HA did not repeat this window |

### 2.4 Mode selection, initialisation and enumeration

| Observation | Source | Limit |
|---|---|---|
| `0x42ce90` reads the first stack argument, after accounting for the prologue, into EDI; `0x400` becomes selector `2`, `0x320` selector `1`, otherwise `0`. The function calls `0x5bed70`, compares several actual and target values and, if they differ, calls `SendMessageA([esi+0xc],0x804,ebp,0)` at `0x42cf46`; if they are equal, `0x698f4c` ("GFX: Skipping SetDisplayMode") is logged and the SendMessage path is skipped. | HA objdump `0x42ce90–0x42cf60`; HA `xxd -g1 -l 128 -s 0x298f30 S3.EXE`; import `ev_8ddd41c2b3c9836ba52bb21bc87405ff0afcfacd392bca800aa72c2a5554427d` | Callers, arg5 and meaning of byte `[esi+0x7c]` open; no run-time values |
| WP1 evidences the direct call `0x45ccc8 -> 0x405c80`; SA reports it as the only incoming call to `0x405c80`. | WP1 `ev_f605a0b5bf3e03a81e1e22ca9a91a8d307774f72e69557e16f14f0181c1563b2`, `ev_bd458306c70bafb12301f3c3520b99c27723bf97b49318bb84aae9c08a011f5e`; SA `ev_4deb3e05b501cdcc8eb1761a19aa7d907e2835bcaa98bbf532a576223aa0d477` | Receiver prologue and stack offset remain open; the semantic assignment of `wParam` is therefore not closed |
| Init region: `SetCooperativeLevel` through `+0x50` with `0x13` at `0x404e43`. After that `0x412370`, `0x412360` and `0x412350` supply values from `[ecx+0x94]`, `[ecx+0x90]` and `[ecx+0x8c]`; at `0x404ebd` a call through `+0x54` follows with two zeros and these three values. | HA objdump `0x404e30–0x404ed0` and `0x412350–0x412380` | Entry of the init function and writers of the config fields open |
| `0x5b6f60` and `0x5b6f90` call `0x5bec00` and then `0x5bed10` with the visible values `0,0,esi,0x5b7810`. | HA objdump `0x5b6f60–0x5b6fc0` | Body and filter logic of the callback `0x5b7810` not analysed |

### 2.5 Presentation and surfaces

| Observation | Source | Limit |
|---|---|---|
| In `0x42cd70` a config-dependent branch at `0x42ce45` leads to `ecx=[esi+0x5f6c0]+4` and `call 0x5bf710`, then to the return at `0x42ce64`. Other branches reach `0x5bee00` with `(1,0)` and/or the common path from `0x42ce09`; there, at `0x42ce2e`, is the indirect call `call [[esi+0x5f6f8]]`. | HA objdump `0x42cd70–0x42ce40` and `0x42ce40–0x42ce90` | Target of the indirect call and object identity open; the flip branch does not pass through this call |
| Flip loop `0x5bf710`: on `0x8876021c`, `Sleep(0)` and a retry follow. The subsequent test `test eax,eax; jne 0x5bf71f` also repeats other non-zero returns without a sleep; the visible return happens at EAX=`0`. | HA objdump `0x5bf710–0x5bf780` | Only this loop; no run-time HRESULT observation |
| CreateSurface caller `0x5bf800`: local structure with `dwSize=0x6c`, flags at first `1` and conditionally `0x1001`; eight dwords are copied, then `call 0x5bec80` at `0x5bf860`. | HA objdump `0x5bf800–0x5bf880` | Pixel-format bit masks and indexed source addressing open |

## 3. Derived – no run-time observation

| Derivation | Basis | Remaining limit |
|---|---|---|
| The observed offsets `+0x18`, `+0x20`, `+0x30`, `+0x48`, `+0x4c`, `+0x50`, `+0x54` and `+0x58` are compatible with `CreateSurface`, `EnumDisplayModes`, `GetDisplayMode`, `Initialize`, `RestoreDisplayMode`, `SetCooperativeLevel`, `SetDisplayMode` and `WaitForVerticalBlank` in the usual IDirectDraw/IDirectDraw2 layout; surface `+0x2c` with `Flip`. | Observed offsets, name strings and GUID context | Run-time interface version and vtable contents unknown; offsets alone do not prove method semantics |
| In `0x405c80` the last size push `640/800/1024` can be interpreted, from the API side, as width and the previous `480/600/768` as height; `0x10` as 16 BPP. In the init path `+0x8c`, `+0x90` and `+0x94` correspond to width, height, BPP in this order of roles. | Push order and `SetDisplayMode` signature | No formal confirmation of the prototype; writers and run-time values of the config fields open |
| `0x65a908` can be interpreted as `CLSID_DirectDraw` `{D7B70EE0-4340-11CF-B063-0020AFC2CD35}`, `0x65a938` as `IID_IDirectDraw2` `{B3A6F3E0-2B43-11CF-A2DE-00AA00B93356}` and `0x65a978` as `IID_IDirectDrawSurface3` `{DA044E00-69B2-11D0-A1D5-00AA00B8DFBB}`. | HA raw bytes plus comparison with known DirectX GUIDs | Derivation, no identity of a loaded run-time object |
| `ScrollMode` can be interpreted as config field `+0x78` with the value range `{0,1}` and error value `0`. | Memory location and clamp from section 2.1 | Receiver object, default before the clamp and run-time consumers open |
| `0x42ce90` contains a mode filter that skips `SetDisplayMode` through the message path if the visible parameters are unchanged. | Comparisons and both control-flow branches | Complete meaning of the parameters, callers and assignment of the receiver open |
| The stack calculation gives the copy target `desc+0x48`: desc is later formed as `esp+4` after the copy pops; during the copy the target, after two additional pushes, is `esp+0x54`. `0x6c` and the 32 bytes copied are compatible with a `DDSURFACEDESC`-like structure and a pixel format contained in it. | HA objdump `0x5bf800–0x5bf880` and explicit stack-offset calculation; corrects SA `desc+0x50` | Exact struct version and bit masks open; no run-time confirmation |
| `0x8876021c` is interpreted from the API side as `DDERR_WASSTILLDRAWING`, `0x80004002` as `E_NOINTERFACE` and `0x13` as a combination of the DirectDraw cooperative-level flags. | Knowledge of API constants plus observed comparisons | No run-time confirmation |

## 4. Evidenced section of the call graph and its gaps

`[B]` = statically observed, `[A]` = derived API/object semantics, `[O]` = open.

```text
Mode selection 0x42ce90 [B]
  ├─> 0x5bed70, COM vtable+0x30 [B call; A GetDisplayMode]
  ├─> visible parameters equal: log 0x698f4c, no SendMessage [B]
  └─> difference: SendMessageA(hwnd=[esi+0xc], 0x804, ebp, 0) [B]
       └─> 0x45ccc8: direct call 0x405c80 [B; O wParam stack slot]
            └─> selector 0/1/2 -> (640,480)/(800,600)/(1024,768), BPP 16 [B values; A roles]
                 └─> COM vtable+0x54 [B call; A SetDisplayMode; O run-time target]

Init region from 0x404dc0 [B window; O function entry]
  ├─> wrapper/connect 0x5bec00 [B call in other paths; A COM creation]
  │    └─> CoCreateInstance(0x65a908, ..., 0x65a938, ...) [B]
  │         └─> COM vtable+0x48 [B call; A Initialize; O run-time target]
  ├─> COM vtable+0x50 with 0x13 [B; A SetCooperativeLevel]
  └─> COM vtable+0x54 with values from +0x8c/+0x90/+0x94 [B; A SetDisplayMode]

Device/mode enumeration
  ├─> 0x5beb90: LoadLibraryA -> GetProcAddress -> call esi [B; O run-time target/args]
  └─> 0x5b6f60/0x5b6f90 -> 0x5bed10, callback 0x5b7810 [B; O callback body/filter]

Surface/presentation path
  ├─> 0x5bf800 -> 0x5bec80 -> COM vtable+0x18 [B; A CreateSurface]
  │    └─> QueryInterface with 0x65a978 [B; A IID_IDirectDrawSurface3]
  ├─> flip branch 0x42ce45 -> 0x5bf710 -> 0x5bf740 -> surface+0x2c [B; A Flip]
  ├─> non-flip branches -> 0x5bee00 (VBL) and/or 0x42ce2e [B]
  │    └─> call [[esi+0x5f6f8]] [B call; O target]
  └─> O: identity of the actual framebuffer and complete object chain
```

This is a section up to the surface and presentation calls, not a completely closed proof up to a run-time framebuffer.

## 5. Open points

1. Run-time target of `call esi` at `0x5bebe3` and passing of arguments to `DirectDrawEnumerateA`.
2. Target of `call [[esi+0x5f6f8]]` at `0x42ce2e`.
3. All COM vtable run-time targets and actual interface versions.
4. Body of the mode enumeration callback `0x5b7810`, mode filter and resolution-dependent parameters.
5. Pixel-format bit masks and indexed source addressing in the CreateSurface path `0x5bf800`.
6. Writers of `config+0x8c/+0x90/+0x94`; SA marked the region `0x51f6xx` as desynchronised in objdump.
7. Entry and callers of the initialisation function before `0x404dc0`.
8. Run-time consumers of `ScrollMode` (`+0x78`) and `ScrollSpeed` (`+0x7c`).
9. Object identity across config, display, wrapper and video-system accesses.
10. Receiver prologue/stack offset at `0x45ccc0` and hence the semantic assignment of `wParam`.
11. Meaning of byte `[this+0x7c]` and arg5 in `0x42ce90`.
12. Complete caller coverage of the direct xrefs reported by SA.

## 6. Limits of search and coverage

| Search / observation | Permissible statement |
|---|---|
| HA objdump windows in sections 2 and 8 | Only the windows actually decoded; linear sweep and immediate decoding can desynchronise or omit indirect accesses |
| SA full-text greps over `.text`, reported range `0x401000–0x6547f5` | Only reported immediate/direct references; no completeness for register-indirect or data-table-based accesses |
| SA region `0x51f6c0–0x51f790` | Marked as needing a check/desynchronised; no mode-table semantics derived from it |
| REA/Ghidra xrefs | Reflect the respective reference-manager coverage; indirect/computed references can be missing |
| SA raw scan `DirectDrawCreate` | Only absence in the byte patterns actually scanned; no statement about strings constructed at run time |
| Negative xref statements | Only within the query and provider limits named in each case; no general absence |
| WP2 as a whole | No new run-time recordings and no run-time baseline |

## 7. Handover to WP3 – currently locked

If WP3 is expressly released later, these are things to check, not a draft patch:

- Note two different `SetDisplayMode` paths: `0x405c80` with immediate selector values and fixed BPP `16`, and the init path at `0x404ebd` with `config+0x8c/+0x90/+0x94`.
- Do not call the immediate selection in `0x405c80` a complete global mode table without further evidence.
- Examine mode filter `0x42ce90`, callback `0x5b7810`, config writers and the desynchronised region `0x51f6xx` separately.
- Do not presuppose that the pixel-format source, the surface/backbuffer object chain and unknown indirect targets are resolved.
- Do not change `ScrollMode` and `ScrollSpeed`; their run-time consumers are open.
- Because of the status **blocked** and the disclosed procedural deviations, WP3 must not be started on the basis of this document alone.

## 8. Main agent's cross-check and procedural deviations

### 8.1 Corrections to the SA draft

1. In `0x405c80` the height is pushed **before** the width; "width pushed first" is wrong.
2. According to the HA stack calculation the 32-byte copy in `0x5bf800` lands at `desc+0x48`, not `desc+0x50`.
3. The flip loop also repeats other non-zero returns; `Sleep(0)` is visible only for `0x8876021c`.
4. The flip branch at `0x42ce45` returns before the indirect call at `0x42ce2e` would be reached; this call does not come after every presentation path without exception.
5. The direct call `0x45ccc8 -> 0x405c80` is evidenced, but the semantic chain `wParam -> selector` remains unclosed because of the open receiver stack offset.
6. The earlier local restore point "no WP2 evidence" is to be corrected according to SA: analysis results are said to have been produced already before the model provider's 404. This chronology is a statement by SA, not an independently proven HA finding.

### 8.2 HA commands and observations

All calls were read-only and related to the artefact identified above or to existing evidence:

- `sha256sum S3.EXE` – expected hash confirmed.
- `git status --short --branch`, `git diff --check` – clean before the document was created, `main...fork/main [voraus 2]` (ahead by 2).
- `jq` on `pe-imports-s3exe.json` – coverage `complete`, eight DLLs, 219 imports, no delay imports; DLL names and the IAT assignments named in section 2.2 read.
- `xxd -g1 -l 192 -s 0x25a900 S3.EXE` – GUID raw bytes read; `xxd -g1 -l 96 -s 0x3a0060 S3.EXE` – strings `DirectDrawEnumerateA` and `ddraw.dll` read; `xxd -g1 -l 128 -s 0x298f30 S3.EXE` – GFX strings read.
- `objdump -D -Mintel --no-show-raw-insn -j .text --start-address=... --stop-address=... S3.EXE` for the windows `0x405c80–0x405d10`, `0x5beb90–0x5bec50`, `0x404e30–0x404ed0`, `0x42ce90–0x42cf60`, `0x412350–0x412380`, `0x5bed70–0x5bedb0`, `0x40c640–0x40c690`, `0x40e090–0x40e0d8`, `0x42cd70–0x42ce40`, `0x42ce40–0x42ce90`, `0x5bf710–0x5bf780`, `0x5bf800–0x5bf880`, `0x5bec80–0x5bed10`, `0x5bed10–0x5bed70`, `0x5bee00–0x5bee40` and `0x5b6f60–0x5b6fc0`.

The HA cross-check does not reproduce every SA search and does not open the five new REA records. HA, SA and WP1 sources are therefore kept separate in this document.

### 8.3 Deviations disclosed by the subagent

1. **REA error and environment:** An initial call failed with `provider_unavailable` (`GHIDRA_INSTALL_DIR is not set`). SA then set `GHIDRA_INSTALL_DIR`, `JAVA_HOME` and PATH prefixes only process-locally and continued the analysis. SA reports not having changed any `REA_*` variable, in particular not `REA_GHIDRA_CHECKPOINT_DIR`; the existing evidence still reports disabled checkpoints. The subsequent environment change had not been expressly released and is one reason for the blocked status.
2. **Temporary file:** `/tmp/wp2-timings.txt` was created briefly by a stderr redirection and, according to SA, deleted at once. That contradicts the strict read-only requirement, even though no project file was affected.
3. **Python and confirmation:** SA used Python to shorten the terminal display but at the same time confirms "no scripts" across the board. This confirmation is therefore not free of contradiction and is not adopted unchecked.
4. **Tool-internal directories:** SA reports REA's own ephemeral `/tmp/rea-ghidra-*` directories as part of the static analysis operation. The main agent did not independently check their contents.
5. **No execution of the target:** SA confirms not having started S3.EXE and not having run any reference code. The main agent itself also carried out only the read-only inspections named in section 8.2; no more extensive blanket clearance is nevertheless derived from the contradictory SA confirmation.

The root `STATUS.md` remains untouched. This documentation contains no patch, no generated lifted code, no raw evidence and no logs. No push and no external publication.
