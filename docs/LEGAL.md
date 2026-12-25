# Legal notes

These are the authors' working notes, not legal advice. If you plan to redistribute anything, get
advice for your jurisdiction.

## Rights and purpose

This project owns no rights to *The Settlers III* or *The Settlers IV* and claims none. The project
exists to preserve the games. This fork is about The Settlers III: its maintainer legally bought *The Settlers III Ultimate
Collection* from GOG.com and wants to keep playing it on current systems. The maintainer has no copy of The Settlers IV. The
code for that game comes from the original project, [rengare/s4-native](https://github.com/rengare/s4-native), whose author
bought both games from GOG.com.

The project supplies no game files and works only with an original copy of the supported GOG versions (S3 Ultimate
Collection 1.60, S4 2.50.1516). Rights holders who object to something in this repository can contact the maintainer,
[Kattuul](https://github.com/Kattuul), on GitHub, and it will be looked at promptly.

## What this project is

A program that runs *The Settlers III Ultimate Collection* from **your own copy of the game** on a modern Linux desktop by
translating the game's machine code to Rust on your machine and supplying the Windows functions the game expects. The same
tools can do this for *The Settlers IV Gold*, the game the original project began with. It is **not a clean-room reimplementation**: the original executables were analysed
(disassembly, decompiler output, run-time observation) and are translated mechanically. A clean-room
project would have had to avoid exactly that. The consequences are deliberate:

- Anything built from the translation contains code derived from the game. The repository therefore
  does not contain it, and a built `s3play` or `s4play` should be treated like the game's own files: do not share it.
- Apart from the single instructions quoted in the analysis notes (see below), the repository contains only code and text written for this project: the lifter, the runtime, the
  host layer, the front end, the tests, the tools and this documentation.
- `tools/lift/functions/*.tsv` (S4 only; The Settlers III is translated without a function list) list the start addresses of the functions of the supported build (plain
  numbers, produced with a decompiler's help, no names, no code).
- `tools/lift_s3.sh` names instruction addresses of `S3.EXE` and a few constants, so that the translated game can read screen
  sizes from guest memory and call the host at certain points. They are addresses and numbers, no code.
- `tools/lift/S3.EXE.patch.tsv` changes one place of `S3.EXE` before it is translated (where a building site shows "0 %
  planiert"). It holds the address, a SHA-256 checksum of the original bytes to recognise the right place, and the 48
  replacement bytes, which were written for this project but do the same calls as the original in another order. Up to
  2026-12-24 the file held the original bytes instead of the checksum; they remain in the Git history.
- The analysis notes in `docs/ziel1-*.md` quote single instructions of `S3.EXE`.
- `tools/lift_all.sh` (S4) names six instruction addresses whose screen-size values the translated GfxEngine reads from
  guest memory instead of having them baked in. They are addresses and numbers, no code.
- It contains one library derived from the *file formats* of The Settlers IV, `s4/formats-clean`, written in a
  **clean-room process**: one side wrote a specification and test vectors from observation of the formats
  (synthetic input files and expected results; no code, names or addresses; the terrain tables are constants taken from the game); a separate implementer (an AI coding agent running in a
  sandbox that showed only that repository) wrote the code from the specification and vectors alone. The
  repository of that library records the process (`PROCESS.md`, `PROCESS-LOG.md`), the evidence about the
  vectors (`vectors/PROVENANCE.md`) and the review (`REVIEW.md`: behaviour, differential fuzzing against a
  reference, token similarity). This reduces, but does not remove, the legal uncertainty: a clean-room process
  is evidence of independence, not a guarantee, and the specification side had read the original's code.
- Earlier versions of the original project contained hand-written ports of single engine functions written from the
  disassembly. They were **removed** from the tree; they remain only in the history of its private repository.
  The program that runs the game (`s4/play`) uses none of them.

## What the repository contains and what it does not

| In the repository | Not in the repository (git-ignored, local only) |
|---|---|
| Lifter, runtime, host, front end, tests, tools, docs, the clean-room format library | The game's executables, DLLs, data files, installers (`extracted/`) |
| Cargo manifests of the generated crates | The generated Rust (`s3/lifted/*/src/`, `s4/lifted/*/src/`: for The Settlers III also the Indeo video codec `ir50_32.dll` of the game, translated like the executable) |
| `tools/hd`, which makes larger graphics for `s3play --hd` from your copy | Those graphics (`*.s3hd`): they are derived from the game's, treat them like the game's own files |
| `tools/hd/render_grass.py`, `render_ground.py` and `make_ground.py`, which make the tiles of `--hd-ground eigen` | The rendered tiles and `ground.bin`: their colours come from the game's ground, treat them like the packs |
| | Decompiler output and Ghidra projects (`export/`, `ghidra/`) |
| | Screenshots and logs of the game (`logs/`) |
| Tests and the code that generates test cases | Generated conformance cases (`s4/x86test/src/cases.rs`) |

Screenshots of the game's art are not committed.

## Third-party material

- **Settlers4-Reforged** (a community reverse-engineering project) was consulted for class and function
  names only. It has no licence; no code was copied from it.
- **Wine's `sserife.fon`** (the free replacement for the raster font MS Sans Serif, LGPL 2.1+, by the Wine project)
  is read at run time from a Wine installation on your computer if there is one, for The Settlers III's text. It is
  not copied into this repository or into a build; without it a TrueType face is used. The Microsoft font itself is
  not used.
- **GOG's patched winmm** (`_INMM.dll` in the Settlers III folder) is not used: the host answers the game's calls to it
  itself, and plays the GOG edition's `Music/TrackNN.ogg` files for the game's CD-audio commands.
- **ffmpeg** is used only as a test oracle on the developer's machine; no ffmpeg code is part of this
  project.
- The launcher for The Settlers IV embeds **Cinzel** and **Alegreya Sans** (SIL Open Font License 1.1) under
  `s4/launcher/assets/fonts/`, with their OFL texts beside them. They are not game assets.
- Rust crates used by the program (among them `sdl3-sys` (with the SDL3 library, zlib licence), `iced-x86`, `ab_glyph`,
  `symphonia`, `libc`) keep their own licences. Before releasing a binary, check them with
  `cargo license` or similar. Liberation Sans, used for text, is under the SIL Open Font License.
- The optional HQ2x presentation filter uses the `hqx` 0.1.1 crate (LGPL-2.1-or-later,
  https://github.com/hey-jj/hqx). It is a separate Rust dependency, not copied game or ReShade code;
  the Scale2x path is implemented in this repository.
- **Super-xBR** by Hyllian (MIT) enlarges the settlers' heads in `tools/hd/superxbr.py`. That file was written after two MIT
  versions of the method and contains their copyright notices (2015, 2016 Hyllian; 2020 Matthew Schwartz) and the licence.
- **upscayl-bin** and the **Real-ESRGAN** models `realesr-animevideov3-x2` and `realesrgan-x4plus`: `tools/hd/make_packs.py`
  only runs the program you installed; neither it nor a model is in this repository. The program (upscayl-ncnn) is under the
  AGPL-3.0, the Flatpak "Upscaler" that brings it under the GPL-3.0. Real-ESRGAN is published under the BSD 3-Clause
  licence (2021, Xintao Wang). Its authors name no separate licence for the trained models; according to their documentation
  the training used the image collections DIV2K, Flickr2K and OST. What follows from that for enlarged pictures has not been
  clarified here; another reason to keep them to yourself.
- *The Settlers* and related names are trademarks of their owners. This project is not affiliated
  with or endorsed by Ubisoft or Blue Byte.

## Licence of this repository

MIT (see `LICENSE`, which names the original author and the maintainer of this fork). It covers the files in this repository. It does not cover the game, the Rust
generated from your copy of it, or a binary built from that: those remain subject to the rights of the
game's owners.
