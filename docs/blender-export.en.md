# Exporting own renderings into graphics packs (2×/3×)

[Deutsch](blender-export.md) · **English**

**Status:** Working basis from AP 4K-04. Describes how own graphics modelled and rendered outside this repository (for example in Blender) are taken into the packs of large graphics (`.s3hd`) — at double (2×) or triple (3×) size. No game files, models or renderings go into the repository; the packs stay local like the game's graphics themselves. The German version is authoritative.

## Tools

| Tool | Purpose |
|---|---|
| `tools/hd/make_packs.py <game folder> --factor 2\|3` | Upscaled base packs from your own copy of the game (AI upscaler). Factor 2 writes `S3HD0001` as before, factor 3 writes `S3HD0002` with the factor as a little-endian u32 in the header. Packs of different factors need separate `--out` folders; an existing pack of another factor is refused with a message instead of being skipped or overwritten. |
| `tools/hd/blender_pack.py BASE.s3hd PLAN.json --factor 2\|3 --out TARGET.s3hd [--keep-unplanned]` | Takes own renderings into a pack. The base pack only supplies the entry keys (offset, clothes, kind, sequence, picture) and is only read. |

Both need only Python 3 with Pillow; `make_packs.py` additionally upscayl-bin with the models named in its docstring.

## The export pipeline for own renderings

A motif is rendered at `render_scale` times the game's pixels (typically 6×, so that 2× and 3× come from the same rendering). `blender_pack.py` reduces it by `render_scale // factor` with a box filter to the target factor, crops it to its contents (alpha above 7; the left/top corner is rounded down to a multiple of the factor so the anchor stays exact) and converts the position: `x = crop_left // factor - anchor_x`, `y = crop_top // factor - anchor_y`. Width and height are the crop size in output pixels. Factor 2 writes `S3HD0001` (bit-compatible with the previous format), factor 3 `S3HD0002` with the factor in the header; the 40-byte entries are unchanged (`s3/play/src/hdpack.rs`).

Important: the crop corner must be rounded to a multiple **of the output factor** (at 3× divisible by 3, not merely even). Rounding to even numbers, as the old 2× scripts did, causes anchor errors of up to two output pixels at 3×.

## Plan schema

```json
{
  "render_scale": 6,
  "file": "13",
  "entries": [
    {"kind": 1, "sequence": 13, "picture": 0, "image": "h_13_0_figur.png",
     "canvas": [200, 170], "anchor": [85, 105]},
    {"kind": 0, "sequence": 16, "picture": 0, "image": "h_13_0_schatten.png",
     "canvas": [200, 170], "anchor": [85, 105]}
  ]
}
```

- `render_scale`: the multiple of the game's pixels rendered at; must be divisible by the factor.
- `file` (optional): the two-digit number of the graphics file. If the base pack is named `<NN>.s3hd`, the number must match — so a plan is never applied to another file's pack by mistake (the pack format itself carries no file number).
- `kind`: 1 = picture (RGBA), 0 = shadow (only its coverage, the alpha channel).
- `sequence`, `picture`: identify the entry in the base pack.
- `image`: a PNG of exactly `canvas × render_scale` pixels; relative paths resolve against the plan's folder.
- `canvas`: the canvas in the game's pixels; `anchor`: the object's position in it, in the game's pixels.
- `light`, `share` (optional): greyscale PNGs of the same size carrying brightness and share of the player's colour. They are required exactly when the base entry has clothes (a player-coloured graphic) and refused otherwise.

Without `--keep-unplanned` the result contains **only** the planned entries (a partial pack). With `--keep-unplanned` the base pack's remaining entries are copied over as well — that requires a base pack **of the same factor**, otherwise the tool stops with a message.

Error cases stop with a clear message and write nothing: invalid factor, `render_scale` not a multiple, unknown or ambiguous key, duplicate plan entries, wrong picture size, empty picture, position/size not fitting the pack format, clothes without `light`/`share`.

## Moving graphics

A graphic can move by itself, for example a flag. For this the pack holds up to 63 further pictures besides the usual entry: the same offset, and as kind `0x40 + i` for a picture and `0x80 + i` for a shadow, with i from 1 and without gaps. The usual entry is the first picture; each picture is shown for 64 ms, then the sequence starts over. A shadow has 1 byte per pixel here too. Versions of `s3play` without this addition show only the first picture. All pictures come from the same pack; season packs do not mix with the pack without a season (`s3/play/src/hdpack.rs`, test `a_moving_graphic_has_all_its_pictures`).

`blender_pack.py` does not create such pictures: `kind` in the plan always names an entry of the base pack. With `--keep-unplanned` it copies existing further pictures over unchanged.

## Fallback semantics for partial packs (binding since AP 4K-02, pinned in AP 4K-04)

A pack is only used when its declared factor equals `--hd-factor`; otherwise it counts as empty (one-time bilingual notice), and a 2× pack is never silently read as 3×. Within a matching pack the fallback chain holds **per graphic**: season pack with matching factor → pack without season with matching factor → the game's own graphic, enlarged by the composer's factor (`s3/play/src/hdpack.rs`, tests `a_partial_pack_falls_back_per_graphic`, `a_pack_of_another_factor_is_not_used`).

This is what the roadmap rule "as long as a new motif is missing, the upscaled version or the original appears" (ROADMAP goal 4) means here: a partial 3× pack does **not** pull intact graphics back to the original — each missing graphic falls back on its own. For a consistent 3× picture the HD folder therefore needs a 3× pack for every file: the upscaled base (`make_packs.py --factor 3`) plus the own motifs (`blender_pack.py --factor 3`, with `--keep-unplanned` on a same-factor base or as a separate partial pack — then the chain above applies per graphic). If both are missing, the original appears enlarged; that is the defined fallback, not an error.

## Stating the origin of each motif

Natively rendered graphics, AI-upscaled graphics and plain resampling are **not** equivalent. Anyone passing packs on or measuring them states the origin per motif (in the local manifest, not in the repository): "natively rendered from an own model", "AI-upscaled from the game copy" or "resampled/original". A 2× graphic enlarged by filters must not be called a native 3× detail graphic. The measurement basis (`docs/messgrundlage-4k.md`) and the evidence register demand the same separation.

## Estimating storage

Before large exports: check free space and keep a reserve. Pixel data scales with the square of the factor — a 3× pack is per graphic about (3/2)² = 2.25× the size of its 2× version; shadows cost 1 byte/pixel, pictures 4, player-coloured ones 6. Rule of thumb per motif: `canvas × factor × factor × bytes-per-pixel`, minus the crop. The packs stay local and are not committed.

## Limits

- Renderings and models stay local; only the tools, the schema, synthetic tests and this doc belong in the repository.
- Player-coloured graphics (clothes) need the brightness/share channels; elaborate figure pipelines (for example with separately rendered masks) are adapted locally, the pattern is here and in `s3/play/src/hdpack.rs`.
- This export does not prove a physical 4K output; for that, `docs/messgrundlage-4k.md` applies.
