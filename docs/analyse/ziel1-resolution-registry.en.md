# WP1 – Resolution, registry and mode logic

[Deutsch](ziel1-resolution-registry.md) · **English**

**Evidence ID:** ZIEL1-WP1-STATIC-001

**Status:** partly completed

**Limit of the statements:** Static analysis of artefacts and instructions only. "Observed" here means observation on the shipped artefact or on Ghidra metadata, not run-time observation.

## 1. Subject of the examination and method

| Item | Finding | Source / limit |
|---|---|---|
| Target | `extracted/gog/S3.EXE`, SHA-256 `00a925cfdcfc3349b5d0f3b8a4c312f01b813e363b4464f6f3d6de17804d950b` | Hash comparison from WP1; statements apply only to this version |
| Method | REA 7.0.0 / Ghidra 12.2 and limited read-only `objdump -D -Mintel` windows | No game, project or reference code run; no run-time instrumentation |
| Evidence | `evidence/ziel1-widescreen-phase1/` and the evidence IDs named below | Local evidence is not committed; shortened harness output does not count as complete evidence |
| Front-end comparison | `s3/play/src/main.rs:894-926` contains the modes `(640,480)`, `(800,600)`, `(1024,768)` and writes `Resolution` as a DWORD | Source code of the front end only, not S3.EXE evidence; do not mix the capitalisation of the path there with the static derivation of the literals |
| Limit of completion | TS53 failed before the analysis with `COMMAND_NOT_FOUND` for `procedure_references` | By express decision of the user, WP1 was partly completed; no corrected substitute call |

## 2. Observed

### 2.1 Resolution object and string helpers

| Observation | Source | Limit |
|---|---|---|
| `"Resolution"` is at `0x697188`; the stored string xref is `0x40c5a2`. | `ev_62809acd1df63b17c3b8de0f3f719e894860ee3bd5e800df085fdeff5663eb8c`, `ev_821b2e0f30728b203e3c6523157bd05f5b520af0b7fe07d4c9034eba65bebe7b` | Stored xrefs are not complete coverage of indirect accesses |
| The 18-byte block at `0x40c5a0` uses `PUSH -1`, `PUSH 0x697188`, `MOV ECX,0x7a7e48`, `CALL 0x401a10` and `RET`. | `ev_5298404ba2dec7e3ba525858b1eaed883e4d2f051e48567566cd37faa5a0df12` | Only this block; no run-time lifetime of the object |
| `FUN_00401a10` ends with `RET 0x8`. Ghidra reports `__stdcall`, but with low confidence and a default signature; the call at `0x40c5a0` additionally uses ECX as the target. | `ev_76bd4335a1949a31aaa8f12bd4f78bf6d1879d5945aa17cd73401cf42d879837`, `ev_5298404ba2dec7e3ba525858b1eaed883e4d2f051e48567566cd37faa5a0df12` | Metadata and the finding at the call site are not blended into a proven calling convention |
| `0x40c590` is not assigned to any regular Ghidra function; the on-the-fly context shows calls to `0x40c5a0` and `0x40c5c0`. | `ev_c0cf22b68a1ea20574f51138379f4423c5967895978cca22f50c37564fead08d`, `ev_f852498cf2d367d10c08c0c6eb22057243f12c325406709e73fdc4c523a416ec` | Code island and partial caller coverage; no calling convention of its own evidenced |
| For `0x7a7e48`, `0x40c5a7` and `0x40c5d0` were reported; `0x7a7e4c` is read at `0x40de13`, `0x40de32` and `0x40f76f`. | `ev_9160d23ee5f9cfa54c52e1de74f041537ea2d175149ab89ebe511d424e0c4fe4`, `ev_e99519d0f7df1547e95c3929afd260f0d20dffed870ffebbc06cdf8e71d1776f`, `ev_1cdfb057758c96a2fc13983055bff7c2d109ba7182fab73f2c503642b8d1dd83` | Only reported direct places; register-relative and indirect accesses remain open |

### 2.2 Building blocks of the registry path, reading and writing

| Observation | Source | Limit |
|---|---|---|
| `0x6959d4` contains `Software\Bluebyte\Siedler3\1.0`, `0x6959f4` contains `\General`. Visible processing places are, among others, `0x40baf2–0x40bafc`, `0x40bb5b–0x40bb69`, `0x40d7b5–0x40d7da` and `0x40f4c6–0x40f4f3`. | `ev_76b90e0a2ad2273b9d64ab667f747a454aef3bbe1a47a6cd514f519c1e119cbe`, `ev_ea5a2cf88026a9cc9ab8c4808354d72fe9bb51a7100bcda6a441e6d27f95d272` | Individual observations of literals and data flow; not yet a run-time path |
| The import evidence assigns `RegOpenKeyExA` to `0x655018`, `RegCreateKeyExA` to `0x655010`, `RegSetValueExA` to `0x655004`, `RegQueryValueExA` to `0x655024` and `SendMessageA` to `0x6552f4`. | `ev_8ddd41c2b3c9836ba52bb21bc87405ff0afcfacd392bca800aa72c2a5554427d` | PE import directory; no import chain bound or actually resolved at run time |
| In the read path follow `0x40de25 CALL 0x618030`, if presence is not established `0x40de2c JE 0x40dee6`, in the presence path `0x40deb8 CALL 0x617c40` and `0x40dec0 MOV [ECX+0x70],EAX`. | `ev_f288934400a8bf870d133064dea0d8b274bd8e68d630adc6e6768fbe3f7a7051`, `ev_f9f2115fab39558057ef1f8ff84b2245e5c790b6e081592c4831323c92a8b2aa`, `ev_f40435e7bb48be39a92f20acb9a46714c43dd9dbed58df63363abd502d60a99b`; bounded objdump TS28 `0x40de13–0x40df00` | Static control flow; `lpType` and run-time value not observed |
| The clamp at `0x40dee6–0x40def4` sets negative or too large values to `0`; `0x40d7ba` sets EDI to `2`. | Bounded objdump TS28 `0x40de13–0x40df00` and TS29 `0x40d700–0x40de13`; function context `ev_f288934400a8bf870d133064dea0d8b274bd8e68d630adc6e6768fbe3f7a7051` | Whether EDI stays unchanged up to the comparison has not been traced completely |
| A 128-byte read from `0x7a7af0` was complete and `00` throughout, including `0x7a7b60 = 0x7a7af0 + 0x70`. | `ev_76065cfccfc69b5105ef53ed151cbefc77f19457ddb9d02376d028aba74d1cd2` | Static memory dump; no run-time default after earlier changes |
| In the write path `0x40f76f` reads the field `0x7a7e4c`, `0x40f7f9` loads `[EDI+0x70]`, and `0x40f80b` calls `0x618000`. | `ev_1cdfb057758c96a2fc13983055bff7c2d109ba7182fab73f2c503642b8d1dd83`; bounded objdump `FUN_0040f4a0`, window `0x40f4a0–0x40f840` | Static chain; no successful write observed |
| `FUN_00618000` contains `PUSH 0x4`, `PUSH EDX`, `PUSH 0x4`, `PUSH EAX`, `CALL 0x617c80` and `RET 8`; `FUN_00617c80` calls through `0x655004` at `0x617cbd`. | `ev_f17a9dc009047ecea27b883b9895e2c5196e0ed58689601213f5ba605a186072`, `ev_cb00e04b8d67c1a29579ef960167b26fe227f4d29dd54973dbcb3178e42639e9`, `ev_722b417014ad2e08daf2d0148d6d231bcad3123275511294cbdfddf74128769c`, `ev_453b4bc9ae6e27cc64726c10b649025f64c7f70dca06ce3374b985096d316165` | Roles of the parameters follow only from the API signature; string helpers and final value name not completely verified |

### 2.3 Mode function and message path

`FUN_00405c80` reads the selector from `[ESP+4]`. The static decoding TS42–TS45 showed the following immediate sequences; the only xref recorded is the direct CALL at `0x45ccc8` (`ev_f605a0b5bf3e03a81e1e22ca9a91a8d307774f72e69557e16f14f0181c1563b2`, instruction `ev_bd458306c70bafb12301f3c3520b99c27723bf97b49318bb84aae9c08a011f5e`).

| Selector | Visible immediate values in order of execution | Observed immediate path | Limit |
|---|---|---|---|
| `0` | `0x1e0` = 480, then `0x280` = 640 | Indirect CALL through `+0x54`, then `0x405d10` with `0x695f50` | Roles of width/height and call signature open |
| `1` | `0x258` = 600, then `0x320` = 800 | Indirect CALL through `+0x54`, then `0x405d10` with `0x695f50` | Roles of width/height and call signature open |
| `2` | `0x300` = 768, then `0x400` = 1024; `0x405ca1` is decoded as `PUSH 0x400` | Common path through `+0x54`, then `0x405d10` with `0x695f50` | Roles of width/height and call signature open |
| others | No size push on the visible remaining path | Error path from `0x405d02` | Only the visible path, no global coverage of values |

| Observation | Source | Limit |
|---|---|---|
| Sender `0x42ce90`: EDI comes from `[ESP+0x80]`, ESI from ECX; EBP becomes `2` for EDI `0x400`, `1` for EDI `0x320`, otherwise `0`. At `0x42cf40` follows `PUSH 0x804`, at `0x42cf46` the CALL through `0x6552f4`. | Bounded objdump TS47 `0x42ce90–0x42d000`; import `ev_8ddd41c2b3c9836ba52bb21bc87405ff0afcfacd392bca800aa72c2a5554427d` | External source of EDI and object behind ESI open; no run-time values |
| Receiver: `0x45ccc0 MOV EDX,[ESP+0x10]`, `0x45ccc4 MOV ECX,[ECX+8]`, `0x45ccc7 PUSH EDX`, `0x45ccc8 CALL 0x405c80`. | Bounded objdump TS50 `0x45cc90–0x45cd00`; CALL instruction `ev_bd458306c70bafb12301f3c3520b99c27723bf97b49318bb84aae9c08a011f5e` | Entry, prologue and net stack difference not proven |
| TS52 reported exactly one xref `0x45cbf8 → 0x45cc9a`, without reference type or procedure context. | `ev_20207b7096e5e7e2786ada3caa19dd8a14bc5b1751f417c77b6c37aad1d0c62e` | An address alone proves neither CALL nor JMP nor a function entry |

## 3. Derived – no run-time observation

| Derivation | Basis | Remaining limit |
|---|---|---|
| `0x7a7e48` can be interpreted as the Resolution string object and `0x7a7e4c` as its `+4`/`_Ptr` field; `0x40c5a0`/`0x40c5d0` as initialisation/teardown. | Object addresses and call sequence from section 2.1 | Interpretation of data flow, no run-time lifetime |
| `FUN_00401a10` can be interpreted as thiscall-like with an ECX target and two stack arguments; Ghidra's `__stdcall` metadatum, by contrast, is only a low-confidence default. | `RET 0x8`, ECX at the call site and Ghidra metadata | Exact calling convention remains open |
| From the literal building blocks and their concatenation follows, statically, `Software\Bluebyte\Siedler3\1.0\General`. From the API side `0x80000002` is interpreted as HKLM and `0xf003f` as an access mask. | Section 2.2; wrappers `FUN_00616900`/`FUN_006164a0` | Run-time path, handle, success of opening/creating and disposition open |
| The value read is a 4-byte candidate. On writing, immediate `4` at the type position is interpreted from the API side as `REG_DWORD` and the other `4` as the data length. | `FUN_00617c40`, `FUN_00618000`, `RegSetValueExA` signature | `lpType` read and actual registry type remain open |
| The branch for a missing value at first keeps the previous field value and then passes through the clamp. The static memory dump has the initial value `0`; the upper clamp limit is `2` if EDI is unchanged. | Control flow `0x40de2c–0x40def4`, `0x40d7ba`, zero read | Run-time default, presetting and complete origin of EDI open |
| Numerically the immediate pairs are compatible with `640×480`, `800×600` and `1024×768`. As a working hypothesis selectors `0/1/2` correspond to these modes. | Section 2.3 | No formal assignment of modes without roles of width/height and consumer signatures |
| According to the `SendMessageA` signature the sender's assignment is `hwnd=EAX ([ESI+0xC])`, `Msg=0x804`, `wParam=EBP`, `lParam=0`. | TS47 and import `0x6552f4` | Whether the receiver uses the same path, and whether `[ESP+0x10]` there is `wParam`, `lParam` or another slot, remains open |

## 4. Open points

1. Complete caller/indirect-call coverage for `0x40c590`, `0x40c5a0`, `0x401a10` and the string objects.
2. Exact prototypes of the string, registry and mode helpers.
3. Run-time registry path, key handle, success of opening/writing, `lpType` read and actual run-time value.
4. Final value name after the string helpers `0x407a50`/`0x4078a0`, which were not analysed completely.
5. Run-time default and presetting of `this+0x70`; complete origin of EDI for the clamp.
6. Roles of width/height, concrete indirect consumers and the connection of the selector to `this+0x70`.
7. External source of EDI and meaning of ESI/`[ESI+0xC]` in the sender.
8. Receiver entry, prologue, net stack difference, calling convention and actual message path at `0x45ccc0`.
9. Reference type and procedure metadata for `0x45cbf8 → 0x45cc9a`; TS53 supplied no analysis of this.

## 5. Limits of search and coverage

| Search / observation | Result | Permissible statement |
|---|---|---|
| Xrefs to `0x7a7b60`, `ev_83f0ce09593b4a15079806899005af20bd9a8c71b8818dfb6c4606142687676e` | Empty result list | No direct xrefs reported by this query; no proof against register-relative or indirect accesses |
| Exact bytes `60 7b 7a 00` in `.text 0x401000–0x654fff`, `ev_cc015bdca195ef38a80e6b4328389ab8e96d19ce0cd0608ed4f111d2b1c055a7` | No hits, `complete:true`, 2,441,216 bytes | Only this pattern and this range; no general absence |
| Bytes `f0 7a 7a 00`, `ev_dcdf10ad31b526701a45452fe2dd977e0fc8ea420c905ef7aa278d2265d17546` | `complete:false` with cursor | Neither a complete list of hits nor a statement of absence |
| Masked load search `8b 40 70` / `ff c0 ff`, `ev_e076a48382f298be5f27dda865025bec10a478bba4af60956f6bdc127d38e1b6` | 65 candidates, `complete:true` | Candidates, not automatically confirmed `+0x70` accesses |
| `PUSH 1024`, `ev_ce6b4b6122790e7eeb6a66ef365df0a18ef1b745ac1774f03ea972156288ebcb`; `PUSH 0x804`, `ev_9121d904a6f6b4864fba7e41227b1bd8b783281579f553a6d560ac93d38ce60b` | 24 and five byte candidates respectively, each `complete:true` | Byte candidates carry no instruction or mode semantics; of the five `0x804` candidates only `0x42cf40` was decoded |
| Bounded objdump TS51 `0x45cc00–0x45cca0` | No prologue that can be assigned reliably in the window | No proof against an earlier prologue |
| TS53 `procedure_references` | `COMMAND_NOT_FOUND`, return code `1`, no evidence ID | CLI syntax blockage, not a negative finding about the target |

Direct xref lists partly contain no reference types; synthetic entry-point references without actionable memory sources are omitted. Negative searches are assessed exclusively within their limits named above.

## 6. Handover to WP2 – things to check only

- `FUN_0040d700`/`this+0x70`: clarify immediate consumers, origin of EDI and default presetting.
- `FUN_0040f4a0`/`0x40f80b`: check semantics of the string helpers, value name and actual write parameters.
- `FUN_00405c80`: clarify indirect targets through `+0x54`, `0x405d10` and `0x695f50` as well as roles of width/height and source of the selector.
- Sender `0x42ce90` and receiver `0x45ccc8`: pass on external origin of EDI/ESI and receiver stack offset as an open question.
- This handover is not a DirectDraw, ScrollMode or mode-table analysis and does not anticipate WP2/WP3.

## 7. Main agent's cross-check

- The existing PE import file was read in structured form with `jq`; the entry for `0x6552f4` reads `name="SendMessageA"`, `hint=532`, `ordinal=null`, `iat_rva=2446068`. That supplements the TS48 output shortened by `grep`, without a new provider call.
- The IDs abbreviated in the subagent's draft were resolved completely from automatic harness records; the documentation uses no abbreviated evidence IDs.
- Before the documentation was created, Git was clean: `main...fork/main [voraus 1]` (ahead by 1), no diffs. Only this new documentation file is intended; no code, no raw evidence, no logs and no game artefacts.
- The root `STATUS.md` remains untouched. No push and no external publication.
