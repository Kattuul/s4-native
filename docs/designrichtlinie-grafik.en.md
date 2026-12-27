# Design guidelines for the graphics

[Deutsch](designrichtlinie-grafik.md) · **English**

**Status:** version of 2026-12-26, binding once included in the main branch (`main`).

These guidelines apply to all redesigned graphics in the game: landscape, ground, buildings, figures, animals, goods and effects. Graphics already accepted remain valid and are revised only on express request. Launcher, menus and text are not part of this version.

**Must** means: a deviation needs the maintainer's consent. **Should** means: a deviation is possible but is justified when the work is presented.

Where there are contradictions, this order applies:

1. an express decision of the maintainer on the individual motif
2. these guidelines
3. the original in the game
4. the statements of the original team (section 9)

## Historical basis

These guidelines follow the development process of the original. In 1998 the Blue Byte team reported in the three-part series "Das Tagebuch der Siedler 3-Macher" ("The diary of the Settlers 3 makers") in the magazine PC Games how graphics, animations and engine came about in 1997. Rules that go back to it carry a reference:

- **[Q1]** PC Games 8/98: style goals, textures, landscape
- **[Q2]** PC Games 9/98: figures, skeleton, animations, building sites
- **[Q3]** PC Games 10/98: buildings, roofs, light

Rules without a reference come from decisions of the maintainer, from measurements of the original or from the requirements of this project. Section 9 shows what was adopted, adapted or replaced, and names the complete sources.

## 1. Guiding idea

The world looks **friendly, cuddly and handmade, never sterile** [[Q1]](#sources). Anyone who knows the original recognises every motif at once and sees more detail than before. The model for how to treat the original is *Age of Empires II: Definitive Edition*. The style reference within the project is the sample scene accepted by the maintainer.

- New graphics **must** reproduce the original: leave nothing out, add nothing.
- Photorealism and a slick rendered look are to be avoided [[Q1]](#sources) [[Q2]](#sources) [[Q3]](#sources).
- Readability at game size takes precedence over richness of detail when enlarged.

## 2. Shapes and proportions

**Principle: lively outlines, clean joints.** The original team deliberately avoided straight, rigid edges [[Q1]](#sources) [[Q3]](#sources). The flush joints are a requirement of the maintainer.

| Slightly irregular | Flush and without gaps |
|---|---|
| Outlines of walls and roofs | Beams on posts and sill beams |
| Edges of stones, tiles and boards | Diagonal braces in the plane of the timber framing |
| Surfaces of wood, plaster and thatch | Window sills, exactly as wide as the opening |
| Size and position of individual stones | Door sills, stepping stones, annexes |

- Irregularity **must** look like handiwork, not like a construction fault. Load-bearing parts do not stand crooked, and nothing floats.
- The irregularity stays small enough that the outline and position of the original are preserved.
- Objects must not penetrate one another.
- Small, important parts such as tools and weapons **should** be slightly oversized, as far as the original shows it [[Q2]](#sources).

## 3. Colour, material and light

- **Colours:** The starting point is the measured hue of the original, somewhat calmer and darker. For roofs the calm, darker red of the sawmill applies. Motifs nevertheless stay clearly distinguishable from the ground.
- **Material:** matt, with visible structure, small unevenness [[Q1]](#sources) and restrained signs of use.
- **Textures:** generated procedurally in Blender, with a handmade look modelled on the hand-painted original textures [[Q3]](#sources). Third-party textures and images from the original must not get into the models.
- **Light:** The sun stands 56° high and comes from the front left. All motifs use the same lighting. The effect of the light is checked carefully, for the original team already put great effort into it [[Q3]](#sources).
- **Shadows:** They are output as a separate image. Their direction is fitted to the original shadow.

## 4. Buildings

- The finished building and the construction stage **must** both be checked and presented. Rendered building sites with scaffolding are part of the original [[Q2]](#sources).
- **Roofs** have priority, because the viewing angle emphasises them strongly [[Q3]](#sources). The shape of the roof is checked against the outline of the original.
- Thatched roofs run over the ridge without a seam or bulge. Slate roofs are closed and have some patina. Tiles protrude only where the original shows it.
- At the top of the roof there is exactly one ridge beam in the middle. Beam ends at the gable are placed identically on both sides of the roof.
- Door openings reach down to the ground. Stepping stones lie in front of them and do not block the entrance.
- In the shell, all parts are connected, including annexes. Struts are counted one by one on the original.
- No terrain may show through joints. As a check, the image is placed on magenta.
- Unclear objects are identified enlarged next to the original. If doubt remains, the maintainer is asked.
- Every people receives its own, recognisable style of building. For new peoples it is recorded before the first building, on the basis of the original and of specialist sources on architecture, as the original team did for the Asian buildings [[Q3]](#sources).

## 5. Figures, animals and animations

- Heads, hands, tools and weapons **may** be exaggerated so that the profession remains recognisable at game size. In the original, settlers are on average only 32 pixels high [[Q2]](#sources).
- Every people has **one base figure**. Professions and ranks arise from exchangeable clothing, tools and equipment [[Q2]](#sources).
- All figures of one body type use **a shared skeleton**, so that movements such as walking or bending down can be reused [[Q2]](#sources).
- The base figure **must** be accepted by the maintainer before professions are made from it. In the original, too, it was agreed on jointly before series work began [[Q2]](#sources).
- Number of images, order and viewing directions correspond to the original. Directions are rendered individually, not mirrored. The original uses six directions [[Q2]](#sources).
- Figure, player colour and shadow are output separately. The original team already rendered several layers for the player colours [[Q2]](#sources).
- Movements are checked as a sequence at game speed, not only as single images.

## 6. Ground, water and transitions

- The ground is flat and fine-grained. Its pattern comes from colour, not from strong relief.
- It stays calm enough for buildings and figures to stand out. Large blades of grass and hard contrasts are to be avoided.
- Transitions deserve special care; the original team developed hundreds of small patterns for them [[Q1]](#sources). They are jagged and frayed. Desert, swamp and lava have an earthy border of uneven width.
- Shores have no dark glow and no strip of foam.
- Water moves calmly: ponds with slight waves, streams flow towards the mouth.
- Tiles must not show any visible repetition across the surface. In the original they are 128×128 pixels in size and can be joined to one another [[Q1]](#sources).

## 7. Tools and technical specifications

**Blender is the preferred tool** for models, materials, animations and rendering. It takes over the role that 3D Studio Max and Photoshop had in the original [[Q1]](#sources) [[Q2]](#sources).

- Models **should** be created through Python scripts of our own, so that every image can be repeated.
- Files **must** be named uniformly by motif, movement, direction and image number. The original team also needed a fixed scheme because of the number of images [[Q2]](#sources).
- Other tools are allowed where Blender does not solve a task sensibly, for example for comparing, colour matching or packing. Replacing Blender for design work needs the maintainer's consent.
- Original graphics and images derived from them are not uploaded to online services.
- AI upscaling fills gaps until a motif has been redesigned. It does not replace a model.

| Specification | Value |
|---|---|
| Projection | Parallel projection, camera 45° high, buildings rotated by 45° |
| Scale | 1 Blender unit = 1 original pixel |
| Origin | Anchor point of the original |
| Rendering | 6×, scaled down to 2× (WQHD) or 3× (4K) |
| Sun | 56° high, 27.5° away from the viewer, strength 4.7, colour (1; 0.95; 0.86) |
| Sky light | 0.2 |
| Frame time in the game | Target below 13 ms |

Viewing angle and sun have been checked for the Roman buildings. Before the first building of a further people they are to be measured again on the original.

## 8. Workflow and acceptance

The workflow follows that of the original team: from the sketch through the model and the test landscape [[Q1]](#sources) to the jointly agreed base figure, and only then to series work [[Q2]](#sources).

1. **Look at the original:** view motif, construction stages and movements enlarged; measure outline, shadow and colours.
2. **Clarify the design:** identify objects and ask open questions. For peoples and base figures, first show a sketch or a simple shape model.
3. **Model:** first shape and proportions, then material and details.
4. **Render a sample** and place it next to the original, greatly enlarged.
5. **Check:** outline, shadow, mean colour, gaps and penetrations.
6. **Look at it in the scene:** in the game next to motifs already accepted, not only cut out. Measure the frame time while doing so.
7. **Present:** original and new version side by side. State openly what has not been seen in the actual course of the game.
8. **Judgement of the maintainer:** accept or rework. New general advice is added to these guidelines.

Work is done in small groups that belong together. The next group begins after the judgement on the previous one.

**Checklist before presenting**

- [ ] Nothing is missing, nothing has been added.
- [ ] Outlines are lively, all joints flush.
- [ ] Nothing floats, penetrates anything else or lets terrain show through.
- [ ] Colours are calm and close to the original, surfaces matt and not sterile.
- [ ] The motif is recognisable at once at normal game size.
- [ ] Construction stages, shadows, player colours and animations have been checked.
- [ ] The motif fits its neighbours in the game; the frame time has been measured.

**Legal:** Models and rendered images stay local as long as it is not settled whether they may be passed on. Original graphics, captures of the game and magazine scans do not belong in the repository.

## 9. Origin of the rules

### From the original to the guidelines

| Procedure of the original team | Evidence | Implementation here | Section |
|---|---|---|---|
| Cuddly, friendly basic tone | Q1, p. 238 | adopted | 1 |
| No sterile images | Q1, p. 238 | adopted | 1, 3 |
| No straight building edges | Q1, p. 238; Q3, from p. 20 | adopted for outlines and surfaces; joints stay flush | 2 |
| Overly realistic figure studies rejected, proportions exaggerated | Q2, from p. 26 | adopted | 1, 2, 5 |
| Strong, high-contrast colours | Q1, p. 238 | **adapted:** calmer and darker, by decision of the maintainer | 3 |
| Hand-painted textures | Q3, from p. 20 | **adapted:** procedural in Blender, with a handmade look | 3 |
| Elaborately placed light | Q3, from p. 20 | adopted | 3 |
| Particular importance of roofs | Q3, from p. 20 | adopted | 4 |
| Specialist literature on Asian architecture | Q3, from p. 20 | adopted for all further peoples | 4 |
| Rendered building sites with scaffolding | Q2, from p. 26 | adopted | 4 |
| One base figure per people, shared skeleton | Q2, from p. 26 | adopted | 5 |
| Six directions, several layers for player colours | Q2, from p. 26 | adopted | 5 |
| Many patterns for ground transitions | Q1, p. 238 | adopted | 6 |
| Fixed naming system for files | Q2, from p. 26 | adopted | 7 |
| 3D Studio Max and Photoshop | Q1, p. 238; Q2, from p. 26 | **replaced** by Blender | 7 |
| Sketch first, then 3D model | Q1, pp. 236 and 238 | adopted | 8 |
| Checking in a recreated 3D landscape | Q1, p. 238 | adopted as checking in the game | 8 |

### Sources

- **Q1:** "Das Tagebuch der Siedler 3-Macher (Teil 1): Schöpfungsgeschichte", with reports by Volker Wertich and Torsten Hess. In: PC Games 8/98, pp. 236–238. [Scan at archive.org](https://archive.org/details/PC.Games.N071.1998.08-fl0n/page/n236/mode/1up)
- **Q2:** "Das Tagebuch der Siedler 3-Macher (Teil 2)", recorded by Petra Maueröder. In: PC Games 9/98, from p. 26. [Scan at archive.org](https://archive.org/details/PC.Games.N072.1998.09-fl0n/page/26/mode/1up)
- **Q3:** "Das Tagebuch der Siedler 3-Macher (Teil 3)", recorded by Petra Maueröder. In: PC Games 10/98, from p. 20. [Scan at archive.org](https://archive.org/details/PC.Games.N073.1998.10-fl0n/page/n19/mode/1up)

Retrieved on 2026-12-26. All content is summarised in our own words.

**Limit of the evaluation:** Q1 was read from the page images, Q2 and Q3 only through automatic text recognition. Page numbers within Q2 and Q3 are therefore not given more precisely.
