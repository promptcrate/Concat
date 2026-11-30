# CapCut Effects → Cupcat Map (Build #11, Stream 9)

**Source:** `CAPCUT-FIRSTHAND-ANALYSIS.md` Part 5 §(a) (pass 4, 30 Nov 2026, 19:16–19:41 PKT).
**Scope:** DOC ONLY. No code change, no rename, no copied asset, no behaviour change.
**Cupcat side verified against disk:** `src/crates/concat-effects/packages/` — 158 dirs total:
133 visual packages with a real non-empty `effect.wgsl` (**45 effect + 57 filter + 31 transition**,
exactly as briefed) + 25 audio-only packages with no WGSL. Every `MATCH` below cites a package
id that was checked to exist with a real `effect.wgsl` (see §E for the check list).

## How to read this map

- **MATCH** — a Cupcat package does the same visual operation. Package id + one line on why.
  A match is about the *operation*, not the name. Where the match is partial (e.g. right look,
  wrong tile count) the gap is stated in the same line.
- **NO MATCH** — no Cupcat package does this. One line on what it would need. A vague thematic
  resemblance is NO MATCH, not a match. A Cupcat *transition* that does something similar is
  NOT a match for an *effect* (different application: transitions join two clips; effects sit
  as 1–2 s clips on a dedicated effects track) — noted as "adjacent" where it exists.
- **IMPOSSIBLE** — the effect as designed cannot be built without a channel this engine does
  not have (person segmentation / face tracking / pose tracking). Not a look-filter problem.
- **Branded/character effects are NO MATCH by definition** — B.Duck anything, Nailoong,
  Money Blooms/Falling/Wind, sale graphics. Never copy a brand.

## Confidence warning

Part 5 behaviour-tested only **six** effects (Old Footage, Colorize B&W, Whiplash, Square Blur,
Film Frame, Face Glitch). Every other CapCut entry in this map is known **by name only** from
the Part 5 lists. Matches below are therefore name + known-Cupcat-description matches, NOT
behaviour-verified against CapCut. If a name turns out to mean something different in CapCut
than its name suggests, the verdict for that row is wrong and must be re-checked in the editor.
This is stated per-row only where the name is genuinely ambiguous.

## Standing difference (not a bug)

CapCut applies an effect by **dragging** a tile onto the timeline as a 1–2 s clip on a
dedicated effects track; clicking a tile does NOT apply it. Cupcat applies from the shelf by
click. That is a deliberate difference. Nothing in this map proposes changing Cupcat's
application model.

---

# A. Video effects — 22 categories, 202 entries

## A1. Trending (10) — 2 MATCH / 8 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Swing | NO MATCH | Pendulum/swing motion of the frame; no swing package (shake is jitter, not swing). |
| Throb | MATCH — `concat.beat-pulse` | Rhythmic pulse on a tempo; beat-pulse brightens on every beat. Scale throb is not included — brightness pulse only. |
| Whiplash | NO MATCH | Motion effect, playback-only, not confirmed in any still (Part 5). `concat.whip-pan` is a *transition*, not an effect — adjacent only. |
| Horizontal Flash | NO MATCH | A flash sweeping horizontally; `concat.flash` is a single burst with no sweep direction. |
| Silky Smooth | NO MATCH | Smoothing / motion interpolation look; no smoothing package (`concat.motion-blur` streaks, it does not smooth). |
| Ripples Clear | NO MATCH | Ripple distortion over the clip; `concat.ripple` is a *transition* (rings + next shot behind) — adjacent only. |
| God Rays | NO MATCH | Volumetric light rays; `concat.lens-flare` is a flare/streak, `concat.bloom-pulse` is bloom — neither is god rays. |
| Negative Graffiti | NO MATCH | Inverted/negative graffiti overlay; there is no invert package and no graffiti overlay. |
| Multi-screen Pop | MATCH — `concat.split-screen` | Picture repeated in tiles (2/3/4/9); multi-screen pop is the same tiling operation. |
| Blink Open | NO MATCH | Blink/eye-open reveal; `concat.iris` is a *transition* (round opening) — adjacent only. |

## A2. Black Friday (10 entries, 9 unique — Dark Cinema listed twice) — 1 MATCH / 9 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Phone Swag | NO MATCH | Branded sale-graphic overlay; never copy. |
| Sales Season | NO MATCH | Sale-graphics overlay; no graphic-overlay channel. |
| Black Friday | NO MATCH | Sale-graphics overlay; no graphic-overlay channel. |
| Monochrome Move | NO MATCH | B&W half is covered by `concat.mono`, but the motion half has no match; a look alone is not this effect. |
| Chromatic Pulse | MATCH — `concat.rgb-flash` | Red, green and blue jump apart in a bright hit and snap back, again and again — a pulsing chromatic split. |
| Dark Cinema (×2) | NO MATCH | Dark cinematic grade + motion; the grade half resembles `concat.moody` / `concat.noir`, but that is a thematic resemblance, not the effect — and its motion behaviour is unverified. |
| Money Blooms | NO MATCH | Branded money-graphics overlay; never copy. |
| Money Wind | NO MATCH | Branded money-graphics overlay; never copy. |
| Money Falling | NO MATCH | Branded money-graphics overlay; never copy. |

## A3. New Year (1) — 0 MATCH / 1 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Gold Star Bloom | NO MATCH | Gold star particle overlay; `concat.bloom-pulse` is highlight bloom, not stars — no particle package. |

## A4. Classic (10) — 5 MATCH / 5 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Swing | NO MATCH | As A1. |
| Super-large Spot | NO MATCH | Spotlight reveal; `concat.vignette` darkens corners, it does not throw a spot. |
| Colorize B&W | MATCH — `concat.mono` | **Behaviour-confirmed in Part 5:** clean grayscale, no grain. `concat.mono` is B&W through a coloured filter (grain optional/off). Closest exact match in the whole map. |
| Square Blur | NO MATCH | Blur confined to a square region/mask; not confirmed in a still (Part 5). `concat.gaussian-blur` is full-frame; `concat.blur-frame` is picture-over-blurred-copy — neither is a masked square blur. |
| Blink | NO MATCH | As Blink Open (A1). |
| Six Screens | MATCH — `concat.split-screen` | Same tiling operation; Cupcat tile counts are 2/3/4/9, **not 6** — the 6-tile layout itself is missing. |
| Strong Sharpen | MATCH — `concat.sharpen` | Crisper edges; same operation, intensity differs only. |
| Halo Blur | NO MATCH | Blurred halo; `concat.glow` is soft bloom around bright parts, not a halo blur — closest, not a match. |
| Four Screens | MATCH — `concat.split-screen` | Four-tile layout is explicitly offered. |
| Motion Blur | MATCH — `concat.motion-blur` | A streak along a line, as if the camera panned; same operation, same name. |

## A5. Hits (10) — 3 MATCH / 7 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Whiplash | NO MATCH | As A1. |
| Fault Freeze | NO MATCH | Freeze-frame glitch; no freeze/hold package. |
| Old Footage | MATCH — `concat.old-film` | **Behaviour-confirmed in Part 5:** B&W + halftone/dot grain, vintage film look, seen twice. `concat.old-film` is faded warm colour, grain, dark corners, weave/flicker, scratches and dust — the direct equivalent (`concat.film-grain` is the grain-only half). |
| Film Frame | NO MATCH | Film-frame border overlay; not confirmed in a still (Part 5). No frame/border package (`concat.blur-frame` is a different thing). |
| Rolling Film | NO MATCH | Whole frame rolling like film through a projector; `concat.vhs-tracking` has a rolling band of torn lines, but that is a tape artefact, not a film roll — closest, not a match. |
| Faulty Signal | MATCH — `concat.glitch` | Broken signal: blocks jump sideways, lines tear, colours slip apart, scan lines show — the same operation. |
| Cross Split | MATCH — `concat.split-screen` | Four-way cross split of the frame; the 4-tile layout covers the operation. Exact cross-divider styling unverified (name only). |
| Golden Bigbang | NO MATCH | Gold particle explosion overlay; no particle package (`concat.falling-dust` is drifting dust, not an explosion). |
| Vignette Flash | NO MATCH | Vignette + flash combined; both halves exist separately (`concat.vignette`, `concat.flash`) but no combined package. |
| Starburst | NO MATCH | Starburst light rays; `concat.lens-flare` has a streak + ring, not a starburst — closest, not a match. |

## A6. B.Duck (10) — 0 MATCH / 10 NO MATCH (all branded)

B.Duck Tropical, B.Duck Likes, B.Duck Splat, B.Duck Pop Up, B.Duck Peeking, B.Duck Tennis,
B.Duck Potion, B.Duck Soccer, B.Duck Jogging, B.Duck Hello — **all NO MATCH by definition.**
Branded character effects; never copy a brand. No Cupcat package does character overlays at all.

## A7. Intro & Outro (10) — 3 MATCH / 7 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Flip Zoom | NO MATCH | Flip + zoom entrance combined; `concat.flip` and `concat.zoom-transition` exist only as *transitions* — adjacent only. |
| Recommendation | NO MATCH | Graphic/text-badge overlay; semantics unclear from the name alone, no matching package either way. |
| Copy Replace | NO MATCH | Semantics unclear from the name alone; no package does a copy/replace of picture content. |
| Whiplash | NO MATCH | As A1. |
| Protruding Post | NO MATCH | 3D pop-out of the subject; needs depth/subject separation — no package. |
| Faint Jitter | MATCH — `concat.shake` | Subtle jitter; `concat.shake` offers handheld drift / nervous jitter — run it at low intensity. |
| Grim Dust | MATCH — `concat.falling-dust` | Dust drifting through the frame; `concat.falling-dust` is dust drift (its warm fade + corner light leak are extras, not the match). |
| Silky Smooth | NO MATCH | As A1. |
| 3-Shot Slam | NO MATCH | Three-shot slam sequence; `concat.split-screen` tiles statically, it does not slam — not a match. |
| 4-in-1 Square | MATCH — `concat.split-screen` | Four tiles in one square; the 4-tile layout covers it. |

## A8. Wild Pics (3) — 0 MATCH / 3 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Flex Cloning | NO MATCH | Cloning the subject needs person segmentation; `concat.split-screen` tiles the whole picture, it does not clone a subject. |
| Spin Unstack | NO MATCH | Spinning unstack; `concat.spin` / `concat.swirl` exist only as *transitions* — adjacent only. |
| Snapshot Impact | NO MATCH | Snapshot flash + impact combined; both halves exist separately (`concat.flash`, `concat.impact`) but no combined package. |

## A9. Party (10) — 3 MATCH / 7 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Slash Vibration | NO MATCH | Directional slash vibration; `concat.shake` is generic jitter, not a slash — closest, not a match. |
| Pulse 2 | MATCH — `concat.zoom-pulse` | Rhythmic pulse; `concat.zoom-pulse` punches in on every beat of a tempo (the scale pulse). Brightness-only variant is `concat.beat-pulse`. |
| Light Burst | MATCH — `concat.flash` | One burst of light when the clip starts; same operation. |
| Color Strobe | MATCH — `concat.rgb-flash` | Repeated coloured flashing hits; `concat.rgb-flash` is RGB jumping apart in bright hits, again and again. |
| Tremor Strobe | NO MATCH | Shake + strobe combined; both halves exist separately (`concat.shake`, `concat.strobe`) but no combined package. |
| Shock Shift | NO MATCH | Shockwave shift; no shockwave package. |
| Jitter Blur | NO MATCH | Jitter + blur combined; `concat.shake` and `concat.motion-blur` exist separately, no combined jitter-blur. |
| Light Streaks | NO MATCH | Light-streak overlays; `concat.motion-blur` streaks the picture itself and `concat.lens-flare` has one streak — neither is a streak overlay. |
| Sliding Mirror | NO MATCH | Mirror that slides; `concat.mirror` is a static reflection, not a sliding one — closest, not a match. |
| Purple Negative | NO MATCH | Purple-tinted negative/invert; there is no invert package. |

## A10. Motion (10) — 4 MATCH / 6 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Swing | NO MATCH | As A1. |
| Box-in Swipe | NO MATCH | Swipe entrance; `concat.push` / `concat.slide` exist only as *transitions* — adjacent only. |
| Nailoong Printer | NO MATCH | Branded character (Nailoong); never copy. |
| Triplet | MATCH — `concat.split-screen` | Three copies of the picture; the three-tile layout is explicitly offered. |
| Throb | MATCH — `concat.beat-pulse` | As A1. |
| Polaroid BG | NO MATCH | Polaroid frame background; `concat.instant-print` is a print *look*, not a polaroid frame. |
| CRT Flicker | MATCH — `concat.flicker` | Flickering CRT light; `concat.flicker` is light stuttering/dipping at random like a failing bulb or old projector. Scanlines are a separate half (see `concat.vhs`). |
| Paparazzi Flash | MATCH — `concat.flash` | Camera-flash bursts; same operation as Light Burst (A9). |
| Floral Mirror | NO MATCH | Mirror + floral overlay; `concat.mirror` is the reflection half only, the floral overlay does not exist. |
| Marker Mashup | NO MATCH | Marker/doodle overlay; no doodle-overlay package. |

## A11. 3D (10) — 2 MATCH / 8 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Prism Mirror | NO MATCH | Prism/mirror refraction of the frame; `concat.kaleidoscope` (mirrored slices round the centre) is the closest geometric-mirror operation but a different look — closest, not a match. |
| CRT Screen | NO MATCH | Full CRT-screen emulation; `concat.vhs` has scan lines + softness but is a tape look, not a CRT — closest, not a match. |
| Magic Library-In | NO MATCH | Themed entrance; no package. |
| Long Queue | NO MATCH | Queue/line effect; no package. |
| Offcolor Copies | MATCH — `concat.chromatic-aberration` | Offset copies in different colours; `concat.chromatic-aberration` pulls red and blue apart toward the edges — the same channel-offset operation. |
| Stock Chart | NO MATCH | Chart overlay; no package. |
| Multi Photo | MATCH — `concat.split-screen` | Multiple photos tiled; same tiling operation. |
| Wheel Gallery | NO MATCH | Rotating gallery wheel; no package. |
| Popping Cards | NO MATCH | Cards popping; no package. |
| Earth Zoom-In | NO MATCH | Zoom into the earth; `concat.zoom-pulse` / `concat.zoom-blur` are zoom motion, not an earth zoom. |

## A12. Light (10) — 0 MATCH / 10 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Horizontal Flash | NO MATCH | As A1. |
| Psyche Echo | NO MATCH | Psychedelic echo over the picture. **Trap:** `concat.echo` is an *audio* package (no WGSL) — it must not be cited here. No visual echo package. |
| Alien Mutant | NO MATCH | Alien distortion; no package. |
| Quartered Chaos | NO MATCH | Quartered split with chaotic motion; `concat.split-screen` tiles statically — closest, not a match. |
| God Rays | NO MATCH | As A1. |
| Beam Wave | NO MATCH | Light-beam wave; no package. |
| Sunray Orbit | NO MATCH | Orbiting sunrays; no package. |
| Stellar Cluster | NO MATCH | Star-cluster overlay; no package. |
| Flood Scanning | NO MATCH | Scanning sweep of light; no package. |
| Candleflames | NO MATCH | Flame overlay; no package. |

## A13. Retro (10) — 4 MATCH / 6 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Negative Graffiti | NO MATCH | As A1. |
| Xmas Photobooth | NO MATCH | Themed frame overlay; no package. |
| Vignette Screen | MATCH — `concat.vignette` | Darkened corners drawing the eye to the middle; same operation. |
| Vignette Jitter | NO MATCH | Vignette + jitter combined; both halves exist separately (`concat.vignette`, `concat.shake`) but no combined package. |
| Leak | MATCH — `concat.light-leak` | Warm light spilling in at the edges, drifting and swelling slowly — the same operation. |
| Film Markers 2 | NO MATCH | Film-marker / sprocket overlays; no package. |
| Film Overlay | MATCH — `concat.film-grain` | Film grain laid over the picture; `concat.film-grain` is dancing grain, the texture of film stock. |
| TV Beats | NO MATCH | TV look + beat pulse combined; halves exist separately (`concat.vhs`, `concat.beat-pulse`) but no combined package. |
| Leak 2 | MATCH — `concat.light-leak` | Same family as Leak (A13). |
| TV Crackle | NO MATCH | TV static/crackle; `concat.glitch` (tearing blocks) and `concat.vhs-tracking` (tape wobble/noise) are adjacent tape/signal artefacts, not crackle. |

## A14. Glitch (10) — 2 MATCH / 8 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Datamosh | NO MATCH | Datamoshing (motion-vector smearing); `concat.glitch` tears blocks sideways, it does not smear motion vectors — closest, not a match. |
| Strange Heatmap | NO MATCH | Heatmap false-colour; no heatmap package (`concat.duotone` is a two-colour print, not a heatmap). |
| Pixel Outline | NO MATCH | Pixelated outline of the subject; `concat.pixelate` is full-frame square pixels, and there is no edge/outline detection. |
| Mosaic Recomposition | NO MATCH | Picture recomposed as mosaic tiles; `concat.mosaic` exists only as a *transition* — adjacent only. |
| Dispersion Fault | NO MATCH | Pixels dispersing; `concat.chromatic-aberration` (fringing) and `concat.glitch-warp` (transition) are adjacent, neither disperses pixels. |
| Mosaic Restore | NO MATCH | As Mosaic Recomposition. |
| Mosaic Flattened | NO MATCH | As Mosaic Recomposition. |
| Wormhole Grid | NO MATCH | Grid warp; no grid-warp effect (`concat.swirl` is a *transition* twist). |
| Color Distortion | MATCH — `concat.chromatic-aberration` | Colour distorted by channel fringing; `concat.chromatic-aberration` is red/blue pulled apart toward the edges. |
| RGB Punch | MATCH — `concat.rgb-flash` | Punchy RGB split hits; same operation as Chromatic Pulse (A2). |

## A15. Distortion (10) — 0 MATCH / 10 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Ripples Clear | NO MATCH | As A1 (`concat.ripple` is a *transition* — adjacent only). |
| Convex Glitch | NO MATCH | Convex bulge + glitch combined; `concat.fisheye` is the bulge half only — closest, not a match. |
| Chain Twist | NO MATCH | Twist; `concat.swirl` exists only as a *transition* — adjacent only. |
| Woozy Mesh | NO MATCH | Mesh warp; no mesh-warp package. |
| Fluid Shock | NO MATCH | Fluid distortion; no package. |
| Drop Sway | NO MATCH | Drop/sway motion; no package. |
| Colorful Twist | NO MATCH | Colourful twist; no package (`concat.kaleidoscope` turns mirrored slices, it does not twist colour). |
| Luminous Whirl | NO MATCH | Whirl + glow; `concat.swirl` is a *transition* — adjacent only. |
| Trippy Ripples | NO MATCH | Ripples + psychedelic colour; `concat.ripple` is a *transition* — adjacent only. |
| Kiss Sticker | NO MATCH | Sticker overlay; no package. |

## A16. Decor (10) — 0 MATCH / 10 NO MATCH

Rainbow Neon, Caution Tapes, Point Frame, Doodly Stars, Snow Mist, Heart 2 Heart, Social Media,
Boxy Confetti, Gothic Frame, Thousand Thunder — **all NO MATCH.** Every entry is a graphic /
sticker / frame / particle overlay. Cupcat has no overlay/sticker channel at all. Closest
single packages, none of which are matches: Rainbow Neon → `concat.neon` (magenta/cyan neon,
not rainbow); Snow Mist → `concat.falling-dust` (drifting dust, not snow/mist).

## A17. Pet (8) — 1 MATCH / 3 NO MATCH / 4 IMPOSSIBLE

| CapCut name | Verdict | Note |
|---|---|---|
| Big Eye Mosaic | IMPOSSIBLE | Enlarged pet eyes in mosaic; needs pet-face detection + tracking — missing channel. |
| Cute Twins | IMPOSSIBLE | Duplicated pet subject; needs pet segmentation — missing channel. |
| Thermal Vision | NO MATCH | Thermal/heat-map vision; no heatmap package. (If it were person-targeted it would be IMPOSSIBLE; as a full-frame false-colour look it is simply absent.) |
| Birthday Doodle | NO MATCH | Doodle overlay; no package. |
| Pet Mitosis | IMPOSSIBLE | Pet splitting/duplicating; needs pet segmentation — missing channel. |
| Tumbling In | NO MATCH | Tumbling entrance; no package. |
| Fisheye Cutie | MATCH — `concat.fisheye` | The bulge of a very wide lens; "Cutie" is framing, the operation is fisheye. |
| Pet Outline | IMPOSSIBLE | Outline traced round the pet; needs pet segmentation — missing channel. |

## A18. Screen (10) — 3 MATCH / 7 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Betamax | MATCH — `concat.vhs` | Tape-format look: colour bleeding sideways, scan lines, softness, tape noise — `concat.vhs` is the tape emulation; Betamax is the same era/format family. |
| MV Cover | NO MATCH | Music-video cover frame; no package. |
| Graphic 3 | NO MATCH | Graphic overlay; semantics unclear from the name alone, no matching package either way. |
| DVD | NO MATCH | DVD-era look; no package (and `concat.vhs` is the wrong artefact — tape, not disc). |
| Lo-Fi | NO MATCH | Lo-fi visual look. **Trap:** `concat.lofi` is an *audio* package (no WGSL) — it must not be cited here. No visual lo-fi package. |
| B&W VHS | NO MATCH | B&W tape look; no single package does it (`concat.vhs` + `concat.mono` stacked would approximate it — a stack is not a package match). |
| Night Watch | NO MATCH | Night-vision/watch look; `concat.night` opens up low light, it is not night vision — closest, not a match. |
| Car Window 2 | NO MATCH | Car-window frame/rain; no package. |
| Camcorder | MATCH — `concat.vhs` | Camcorder tape look: colour bleed, scan lines, softness, tape noise — the same operation as Betamax (A18). |
| 1998 | MATCH — `concat.vhs` | Late-90s tape look; `concat.vhs` is the tape emulation for that era. |

## A19. Sparkle (10) — 0 MATCH / 10 NO MATCH

Dreamland 4, Glitter Drift, Glitters Fly, Star Fireflies, Polychromatic, Glitter Fall,
Diamond Stars, Plankton Sparks, Dreamy Halo, Romantic Glitter — **all NO MATCH.** Every entry
is a sparkle/glitter/star particle overlay. Cupcat has no particle package. Closest, none of
which are matches: Dreamland 4 → `concat.dreamy` (hazy bloom, not sparkles); Dreamy Halo →
`concat.halation` (halo round blown highlights) / `concat.glow` (soft bloom); Polychromatic →
`concat.cyberpunk` / `concat.vaporwave` (magenta/cyan, not multi-colour).

## A20. Texture (10) — 1 MATCH / 9 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Painting | NO MATCH | Painterly filter; `concat.retro-cartoon` is flat bands with inked edges (comic print), not a painting — closest, not a match. |
| Flame Wielder | NO MATCH | Flame overlay; no package. |
| Paper Slideshow | NO MATCH | Paper slideshow; no package. |
| Neon Outline | NO MATCH | Neon outline; needs edge/outline detection — no package (`concat.retro-cartoon` has inked edges, not neon outlines). |
| Folds 4 | NO MATCH | Fold effect; no package. |
| Paper On Bricks | NO MATCH | Texture overlay; no package. |
| Halftone Circle-In | MATCH — `concat.halftone` | Picture reduced to a grid of black and white dots; the halftone half matches exactly. The circle-in entrance is not part of the package. |
| Heat Texture | NO MATCH | Heat-shimmer texture; no package. |
| Doodle Diary | NO MATCH | Doodle overlay; no package. |
| Poison Green | NO MATCH | Toxic-green grade; `concat.mint-haze` (soft green) and `concat.spooky` (green-cyan cast) are green grades, but neither is a saturated poison green — closest, not a match. |

## A21. Comics (10) — 1 MATCH / 9 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Pop | NO MATCH | Comic pop-art look/sticker; `concat.retro-cartoon` (comic print) and `concat.posterize` (flat colour bands) are adjacent looks, not this effect. |
| Warning | NO MATCH | Comic warning sticker/text overlay; no package. |
| Question Marks | NO MATCH | Sticker overlay; no package. |
| Splice | NO MATCH | Semantics unclear from the name alone; no package does a splice of picture content. |
| Like | NO MATCH | Sticker overlay; no package. |
| WOW | NO MATCH | Sticker/text overlay; no package. |
| Fire Edges | NO MATCH | Fire-edge overlay; no package. |
| Oh My God | NO MATCH | Sticker/text overlay; no package. |
| Trio | MATCH — `concat.split-screen` | Three comic panels; the three-tile layout covers the panel operation. The comic styling is not included. |
| Super Like | NO MATCH | Sticker overlay; no package. |

## A22. Split (10) — 3 MATCH / 7 NO MATCH

| CapCut name | Verdict | Note |
|---|---|---|
| Multi-screen Pop | MATCH — `concat.split-screen` | As A1. |
| Multi Split | MATCH — `concat.split-screen` | Multiple split tiles; same tiling operation. |
| Stack Worm | NO MATCH | Stack/worm distortion; no package. |
| Film Bleach 4x | NO MATCH | Four screens with a bleach look combined; halves exist separately (`concat.split-screen`, `concat.bleach-bypass`) but no combined package. |
| Six Screens | MATCH — `concat.split-screen` | As A4 — tile counts are 2/3/4/9, not 6. |
| Quartet Flash-In | NO MATCH | Four screens flashing in; halves exist separately (`concat.split-screen`, `concat.flash`) but no combined package. |
| Polaroid Shake | NO MATCH | Polaroid + shake; no polaroid package at all. |
| Stack Twist | NO MATCH | Stack/twist distortion; no package. |
| Alt. B&W | NO MATCH | Alternating colour/B&W across split screens, by the name; no single package alternates (`concat.mono` is the B&W half only). |
| Destructured Cube | NO MATCH | Cube deconstruction; `concat.cube` exists only as a *transition* — adjacent only. |

---

# B. Body effects — 10 categories, 87 entries, 0 MATCH

Every Body effect is applied to the **detected person** (Part 5: thumbnails show the effect on a
person; Face Glitch was observed as a glitch band across the man's forehead during playback).
Cupcat has no person segmentation, no face tracking and no pose tracking. So the whole tab is
blocked by the same missing channel — **do not match Body effects to look filters** (e.g. do
not map "Lightning" to a flash, or "Ghost" to a transparency trick). A full-frame look is not
a body effect.

## B1. Trending (10) — 0 MATCH / 0 NO MATCH / 10 IMPOSSIBLE

One-way Shift, Partial Blur, Face Glitch, Electro Border 2, Fragment Clone, In My Heart,
Distorted Strip, Rainbow Fluid, Light Trails, Infinite Echoes — **all IMPOSSIBLE.**
Face Glitch is the one Body effect Part 5 observed: a subtle horizontal glitch band across the
forehead during brief playback, nothing in a still. Partial Blur needs a person mask (Cupcat's
`concat.gaussian-blur` is full-frame). Electro Border 2 / Fragment Clone / Infinite Echoes need
the body's outline or a body duplicate.

## B2. Pro (5) — 0 / 0 / 5 IMPOSSIBLE

Flame Outline 2, Paper Stroke, Fan Out, Fragment Clone, Infinite Echoes — **all IMPOSSIBLE.**
Outlines/strokes traced round the figure and body duplication need segmentation.

## B3. Hits (10) — 0 / 0 / 10 IMPOSSIBLE

Stars Orbit, Figure Glare, Stellar Aura, Stellar Burst, Vibrant Star Power, Fluorescent Kitty,
Streamer Stroke, Speed Streaks, Ghost, Hellfire — **all IMPOSSIBLE.** Orbiting/aura effects are
anchored on the figure; Ghost is a semi-transparent duplicate of the person; Hellfire/Fluorescent
Kitty are body-anchored overlays.

## B4. Clone (10) — 0 / 0 / 10 IMPOSSIBLE

Quick Cloning, Clone Snap, Divine Clones, Clone Pull, Rotary Cloning, Clone Spring, Clone Sway 2,
Colorama Clone 2, Springy Clone, Emotional Freeze — **all IMPOSSIBLE.** Cloning the person in
place needs person segmentation (and, for the animated ones, tracking). `concat.split-screen`
tiles the whole picture; it does not clone a subject.

## B5. Glowing lines (10) — 0 / 0 / 10 IMPOSSIBLE

Whirlpool, Totem, Technology 1, Smashed Heart, Lightning Explosion, Musical Notes 2, Flame Trails,
Shape Trails, Star Trails, Shape Trails 2 — **all IMPOSSIBLE.** Trails/lines that follow the
body's movement need pose/body tracking.

## B6. Stroke (10) — 0 / 0 / 10 IMPOSSIBLE

Sketch Border, Neon Figure, Dotted Outline, Heart Outline, Cute Outline, Love Outline,
Frame Scatter 2, Electro Border 2, Figure Glare, Faulty Frame — **all IMPOSSIBLE.** Every entry
is an outline/border/frame drawn round the detected figure — segmentation is the whole effect.

## B7. Hallucination (10) — 0 / 0 / 10 IMPOSSIBLE

Elevator, Sparkly Danger, Buffering, Stars Orbit, Stellar Burst, Stellar Aura, Vibrant Star Power,
Distorted Whirl, Axis Rotation, Chroma Diffusion — **all IMPOSSIBLE.** All are applied to the
person (rotation, whirl and diffusion of the figure, auras/orbits anchored on it).

## B8. Superpowers (11) — 0 / 0 / 11 IMPOSSIBLE

Red Veins, Violet Galaxy, Futuristic Lab 2, Happy New Year, Tiger Cub, Roaring Tiger, Face Glitch,
Lightning, Eye Reflection, Tyndall Effect, Light Trails — **all IMPOSSIBLE.** Veins/galaxy/tiger
are painted onto the body/face; Face Glitch and Eye Reflection need face tracking; Lightning and
Light Trails are body-anchored. (Note: the tab's "Lightning" must not be matched to a flash —
it is lightning on the person.)

## B9. Role (1) — 0 / 0 / 1 IMPOSSIBLE

Unfair — **IMPOSSIBLE.** A role effect applied to the person; semantics unclear from the name
alone, but the tab makes it person-targeted by definition.

## B10. Mood (10) — 0 / 0 / 10 IMPOSSIBLE

Starry Vortex, Doodle Mood, Like, Laughing-crying, Angry, Departing Soul, Cool, Red Face,
Crackling, Shy — **all IMPOSSIBLE.** Facial-expression/mood overlays (laughing-crying, angry,
shy, red face) need face tracking; the rest are person-anchored overlays.

---

# C. Counts

## C1. Video effects, per category (entries counted per listing, repeats included)

| Category | Entries | MATCH | NO MATCH | IMPOSSIBLE |
|---|---:|---:|---:|---:|
| Trending | 10 | 2 | 8 | 0 |
| Black Friday | 10 | 1 | 9 | 0 |
| New Year | 1 | 0 | 1 | 0 |
| Classic | 10 | 5 | 5 | 0 |
| Hits | 10 | 3 | 7 | 0 |
| B.Duck | 10 | 0 | 10 | 0 |
| Intro & Outro | 10 | 3 | 7 | 0 |
| Wild Pics | 3 | 0 | 3 | 0 |
| Party | 10 | 3 | 7 | 0 |
| Motion | 10 | 4 | 6 | 0 |
| 3D | 10 | 2 | 8 | 0 |
| Light | 10 | 0 | 10 | 0 |
| Retro | 10 | 4 | 6 | 0 |
| Glitch | 10 | 2 | 8 | 0 |
| Distortion | 10 | 0 | 10 | 0 |
| Decor | 10 | 0 | 10 | 0 |
| Pet | 8 | 1 | 3 | 4 |
| Screen | 10 | 3 | 7 | 0 |
| Sparkle | 10 | 0 | 10 | 0 |
| Texture | 10 | 1 | 9 | 0 |
| Comics | 10 | 1 | 9 | 0 |
| Split | 10 | 3 | 7 | 0 |
| **Video total** | **202** | **38** | **160** | **4** |

## C2. Body effects, per category

| Category | Entries | MATCH | NO MATCH | IMPOSSIBLE |
|---|---:|---:|---:|---:|
| Trending | 10 | 0 | 0 | 10 |
| Pro | 5 | 0 | 0 | 5 |
| Hits | 10 | 0 | 0 | 10 |
| Clone | 10 | 0 | 0 | 10 |
| Glowing lines | 10 | 0 | 0 | 10 |
| Stroke | 10 | 0 | 0 | 10 |
| Hallucination | 10 | 0 | 0 | 10 |
| Superpowers | 11 | 0 | 0 | 11 |
| Role | 1 | 0 | 0 | 1 |
| Mood | 10 | 0 | 0 | 10 |
| **Body total** | **87** | **0** | **0** | **87** |

## C3. Grand total — 289 entries

| Group | Entries | MATCH | NO MATCH | IMPOSSIBLE |
|---|---:|---:|---:|---:|
| Video effects | 202 | 38 (19%) | 160 (79%) | 4 (2%) |
| Body effects | 87 | 0 | 0 | 87 (100%) |
| **Total** | **289** | **38 (13%)** | **160 (55%)** | **91 (31%)** |

Only **20 distinct Cupcat packages** account for all 38 video matches (most are one package
covering several CapCut names — `concat.split-screen` alone covers 10 entries). No Cupcat
package is a match for any Body effect.

---

# D. Closest genuine matches worth surfacing in the UI

No renames were made (out of scope for this doc). These are suggestions only, for a later
UI decision — the Cupcat name stays as-is unless the user orders a change.

1. **Split Screen is the workhorse.** CapCut names the same operation many ways — Six Screens,
   Four Screens, Multi Split, Multi Photo, Multi-screen Pop, Triplet, Trio, 4-in-1 Square.
   Surfacing `concat.split-screen` with its tile counts visible (2 / 3 / 4 / 9) in the shelf
   would capture all of those searches. Gap to state honestly: there is **no 6-tile layout**,
   so "Six Screens" is a partial match.
2. **Old Footage → Old Film.** CapCut's "Old Footage" is arguably the clearer label for
   `concat.old-film`, and it is one of only two behaviour-confirmed matches. A search alias
   ("old footage") would be honest; a rename would not be — the package is fine as named.
3. **Colorize B&W → Mono.** The other behaviour-confirmed match. "Mono" is already clear;
   "Colorize B&W" as a search alias would be honest. Note `concat.mono` has an optional grain
   that must be off to equal CapCut's clean grayscale.
4. **Tape-era names → VHS.** Betamax, Camcorder and 1998 are all the same operation as
   `concat.vhs` (tape look). "Betamax / camcorder / 1998" as search aliases for VHS would be
   honest. B&W VHS is NOT covered by VHS alone (needs VHS + Mono stacked).
5. **Faulty Signal → Glitch; RGB Punch / Chromatic Pulse → RGB Flash; Color Distortion /
   Offcolor Copies → Chromatic Aberration.** CapCut splits the glitch family by flavour;
   Cupcat has three packages that cover the flavours genuinely. Surfacing them together under
   a "Glitch" shelf (they already share the Glitch category in Cupcat) is the honest grouping.
6. **Leak → Light Leak; Film Overlay → Film Grain; Vignette Screen → Vignette; CRT Flicker →
   Flicker; Paparazzi Flash / Light Burst → Flash; Strong Sharpen → Sharpen; Motion Blur →
   Motion Blur.** Identical or near-identical names for the same operation — these need no
   alias at all; they are already findable.
7. **Throb → Beat Pulse; Pulse 2 → Zoom Pulse.** CapCut's pulse names map onto Cupcat's two
   tempo pulses (brightness vs scale). Worth one line of shelf copy distinguishing them
   ("brightens on the beat" vs "punches in on the beat"), because the CapCut names do not
   say which is which.
8. **Faint Jitter → Shake (low intensity); Grim Dust → Falling Dust; Halftone Circle-In →
   Halftone; Fisheye Cutie → Fisheye.** Genuine matches whose CapCut names are cuter than the
   operation. No rename needed; the Cupcat names already describe the operation better.

What is deliberately NOT in this list: anything from the Sparkle, Decor, Light, Distortion or
B.Duck categories (no particle / overlay / sticker channel exists), anything Body (missing
segmentation channel), and any "closest, not a match" from §A (God Rays, Datamosh, Rainbow
Neon, Dreamy Halo, Poison Green, etc.). Those stay NO MATCH until a real package exists.

---

# E. Verification & honest limits

## E1. Package-id verification (run 30 Nov 2026)

All 20 package ids cited as MATCH were checked on disk in
`src/crates/concat-effects/packages/<id>/`: each has a non-empty `effect.wgsl` and a matching
`effect.toml` id. Verified: `concat.split-screen`, `concat.mono`, `concat.sharpen`,
`concat.motion-blur`, `concat.old-film`, `concat.glitch`, `concat.beat-pulse`,
`concat.zoom-pulse`, `concat.flash`, `concat.rgb-flash`, `concat.shake`,
`concat.falling-dust`, `concat.fisheye`, `concat.vhs`, `concat.halftone`,
`concat.chromatic-aberration`, `concat.flicker`, `concat.vignette`, `concat.light-leak`,
`concat.film-grain`. (WGSL sizes 481–3,550 bytes; kinds: 13 effect, 7 filter — no transitions
cited as effect matches.)

Inventory check that produced the 133 number: 158 dirs in `packages/`; 133 contain a `.wgsl`
(45 `kind = "effect"` + 57 `kind = "filter"` + 31 `kind = "transition"`); the other 25 are
`kind = "audio"` with no WGSL. The brief's "133 real WGSL visual effects" is confirmed exactly.

## E2. Traps avoided (same-name, wrong channel)

- `concat.echo`, `concat.lofi`, `concat.distorted`, `concat.underwater`, `concat.vinyl` are
  **audio** packages (no WGSL). They were NOT matched to Psyche Echo, Lo-Fi, or any visual
  effect of a similar name. There is no visual echo and no visual lo-fi in Cupcat.
- These are **transitions, not effects**, and were NOT counted as matches even where the
  operation is adjacent: `concat.ripple` (Ripples Clear / Trippy Ripples), `concat.mosaic`
  (Mosaic Recomposition/Restore/Flattened), `concat.swirl` (Chain Twist / Luminous Whirl),
  `concat.whip-pan` (Whiplash), `concat.cube` (Destructured Cube), `concat.iris` (Blink Open),
  `concat.flip` (Flip Zoom), `concat.zoom-blur-transition` / `concat.glitch-transition`.
  A transition joins two clips; an effect sits on a clip. Conflating them would overstate
  coverage by ~15 rows.

## E3. Limits carried forward from Part 5 (do not re-derive, do not soften)

- **Motion/dynamic effects are playback-only.** Whiplash, Square Blur, Film Frame and Face
  Glitch showed no visible change in paused stills; Face Glitch showed only a subtle,
  intermittent horizontal band across the forehead during brief playback. Any verdict on a
  motion effect in this map is therefore name-based, and a still-image comparison cannot
  confirm or refute it.
- **Mid-transition frames were not captured** (transitions run ~0.5–1 s; playhead timing was
  imprecise). This map does not cover transitions; the transition lists in Part 5 §(b) are
  a separate mapping job.
- **Thumbnails do not auto-play.** Effect thumbnails are square ~70×70 still sample images
  (person / city skyline / duck), lazy-loaded with grey placeholders; the same frame was
  shown across ~25 minutes of screenshots. Hover-to-animate was NOT tested. Cupcat's shelf
  cards should not be assumed to behave like CapCut's thumbnails, and vice versa.
- **"View all" may show more names** than the 10-per-row lists Part 5 recorded; the counts
  above are for the listed names only. If a later pass records more, this map needs the new
  rows appended, not a recount from memory.
- **Undo is destructive in CapCut's editor** (Ctrl+Z removed more than the last effect drag
  and lost a clip during pass 4). Irrelevant to Cupcat, but it is why some Part 5 lists may
  be short a row or two — notably Wild Pics (3 names) and New Year (1 name).
- **Only two matches are behaviour-confirmed** (Colorize B&W → Mono, Old Footage → Old Film).
  Everything else is a name + Cupcat-description match. A future in-editor pass that actually
  drags each CapCut effect and watches playback is the only way to upgrade the rest from
  "name match" to "confirmed match".
