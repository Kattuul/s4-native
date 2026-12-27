# Project rules of Terra Renovata

[Deutsch](AGENTS.md) · **English**

These rules apply equally to people and automated tools. They are expressly **LLM- and harness-agnostic** and do not presuppose any particular language model, product or execution system.

## Protection and publication
- Use only your own, legally obtained game files.
- Never commit installers, game binaries, DLLs, game data, saved games, screenshots, logs or locally generated lifted code.
- Do not publish built `s3play` binaries; see `docs/LEGAL.md`.
- Never use the maintainer's real name in files, commits, pull requests or issues; use "Kattuul" or "Maintainer" instead. Also check the commit author, e-mail address and local paths.
- No links to sessions of AI tools in files, commits or pull requests, and no `Claude-Session:` line either.
- Check the diff and the file list before every commit; publish externally only when expressly asked to.

## Languages
- German is the primary language of the repository; English is the working language for people who speak another one.
- Every document exists twice: `NAME.md` in German, `NAME.en.md` in English, with a switch line below the title. Whoever changes one version changes the other in the same commit.
- Where the two differ, the German version applies. Exception: in `s4/formats-clean` the English original is authoritative, because it documents the clean-room process.
- `LICENSE` stays unchanged and in English only. The issue templates hold both languages in one form, German first.
- Program texts exist in both languages too: messages of `s3play` with `say!`/`tr!` (`s3/play/src/lang.rs`), texts of the launcher with `tr` and an entry in `s3/launcher/englisch.py`. Only debugging output is in English alone.

## Preserve the architecture
- Original game code is lifted locally; handwritten and generated code stay separate.
- Presentation filters change neither game logic nor guest coordinates or saved games.
- Real widescreen is not the same as stretching or cropping; the visible part of the map and the HUD must be checked explicitly.
- Modernised controls stay optional; the original behaviour remains the default and is regression-tested.
- Vulkan is kept as an interchangeable backend path; the software path remains the reference and the fallback.

## Graphics
- The [design guidelines](docs/designrichtlinie-grafik.en.md) apply to all redesigned game graphics; read them before any graphics work. Blender is the preferred tool.

## Evidence and collaboration
- Before making changes, read the Git status, existing diffs and relevant documentation; do not overwrite other people's work.
- Keep changes small and check them with the existing tests and targeted regression tests.
- Give every statement in `EVIDENZREGISTER.md` its source, command or observation, and its limits.
- Distinguish clearly between checked automatically, checked by hand and not checked; do not derive general validity from single tests.
- Update `ROADMAP.md` when goals or scope change.
- The root `STATUS.md` is strictly local and must be neither committed nor published.
- The published status is in `README.md` (section "Status") and, for each goal, in `ROADMAP.md`; both are maintained with every change to the feature set.
- Do not commit backup, cache or temporary files.
- Finally, check the saved files, `git diff --check`, the test results and the publication limits.
