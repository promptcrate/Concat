# CapCut caption-animation port plan — Cupcat

**Status: PLAN ONLY — no code written, nothing committed or pushed.**
Date: 2026-11-30. Branch: `cupcat-rename-anim` (HEAD `2cbdfe6c`, Build #9 delivered).

**Sources:** `CAPCUT-FIRSTHAND-ANALYSIS.md` (web-editor lists, §§1–9),
`CAPCUT-CAPTION-SPEC.md` (behaviour spec), `CAPTION-PIPELINE-AUDIT.md`
(pre-redo audit), `CAPTION-PRIMITIVES-NOTES.md` (what Stream C actually
built: word timings persisted, Travel/Fill highlight, Soft/Pop/Slide word
fx, Bounce/Elastic/Stomp, Drift/Shimmer, 116-entry library).

**Pending input — read before coding:** the browser deep-observation pass
running in task `8b5db1f9` (auto-captions attempt + per-animation behaviour:
which Captions-tab effects are truly per-word, how In/Out/Loop/Captions
combine, Apply-to-all behaviour). The table below is built from CapCut's
**names + the spec's behaviour categories + the firsthand lists**. Where
the browser report contradicts a row (e.g. an effect I mapped to a reveal
knob turns out to be whole-line), the browser report wins — correct the
row first (step 0, §4). Auto captions in CapCut stay sign-in + Pro gated
(firsthand §1); the port does **not** depend on them — Cupcat's local
whisper path already returns word timings.

## 0. How to read the verdicts (the bright line)

- **DIRECT** — the entry's defining motion (the thing the eye tracks:
  slide direction, pop, spin, bounce, fade, scale, wipe direction,
  word-by-word arrival) is an existing Cupcat primitive. Decorative skin
  (sparkles, glow, gold dust, ice, crystal) is **dropped in the honest
  rename** — same precedent as the audit's Glow→Bright renames. The
  Cupcat name says what actually renders.
- **NEW-PRIMITIVE** — the defining motion needs a new engine primitive.
  Each one below names the primitive and the exact mechanism.
- **IMPOSSIBLE** — no primitive, existing or feasibly new, can draw the
  named visual, because the visual *is* the missing channel (blur,
  per-word colour, per-letter, font swap, audio reactivity, true 3D,
  channel split, gradient). The row still names the closest honest
  Cupcat stand-in — but the verdict stays IMPOSSIBLE because the named
  effect itself cannot be delivered.

**Engine facts the table assumes** (all verified in the notes/audit):

- One `Pose` (dx, dy, scale, rotation, opacity, stretch_x/y) per whole
  clip — `concat-core/src/motion.rs:319` `Motion::pose_at`. A title is
  baked once to a static PNG (`concat-host/src/titles.rs:440-490`); glyphs
  cease to exist as objects. There is **no per-word transform channel**.
- The only per-word data at the GPU is the `RevealMap`
  (`concat-core/src/shader.rs:220-290`): one byte per pixel holding
  `index / word_count` (background = 1.0). It encodes **order only**.
- The `concat.caption-reveal` shader knobs today
  (`src/crates/concat-effects/packages/concat.caption-reveal/effect.toml`):
  `progress`, `word_step`, `highlight` (0 Off / 1 Travel / 2 Fill),
  `soften`, `slide`, `flash`. `WordFx`: None / Soft / Pop / Slide.
- `Move` (17): Fade, SlideLeft/Right/Up/Down, ZoomIn, ZoomOut, Pop,
  Drop, Rise, Spin, Flip (2D `cos()` squash), Swing, Squash, Bounce,
  Elastic, Stomp. `Cycle` (11): Pulse, Heartbeat, Float, Wiggle, Sway,
  Jitter, Spin, Flicker, Breathe, Drift, Shimmer.
- `CaptionAnimationEntry` (`src/crates/concat/src/panes/captions.rs:1048`):
  `{ name, family, enter, exit, repeat, reveal, highlight, word_fx }` —
  one pick sets the **whole combo** via `apply_caption_animation`
  (`studio/inspector.rs:541`) → `SetCaptionLook`. CapCut's model is
  **four independent slots** (one pick per slot, composable); Cupcat's is
  one combo pick. That gap is a Phase-2 model change (§3, §4 step 5),
  not a library change.
- Timing is already CapCut-like: `animation_motion_for`
  (`panes/captions.rs:2268`) — enter ≈ ⅓ of caption (0.15–0.5 s), exit
  ≈ ⅕ (0.1–0.25 s), enter+exit ≤ 70%, loop lap = caption length
  (0.3–2.0 s). CapCut has no duration control either (firsthand §3).
- One `CaptionLook` per lane by design; a caption look never varies
  per caption on a lane (audit §7.11).

## 1. Mapping tables

Counts are rows in the firsthand lists (duplicates counted where noted).

### 1.1 In — 77 rows (76 unique; "Sparkle Trail" listed twice)

| CapCut names (count) | Cupcat combo | Cupcat honest name | Verdict |
|---|---|---|---|
| Zoom In, Slide Right, Slide Up, Spin In 1, Dissolve, Bounce In, Spring, Pop Up, Elastic Telescopic II, Flipping (10) | ZoomIn / SlideRight / SlideUp / Spin / Fade / Bounce / Elastic / Pop / Elastic / Flip | Zoom In, Slide Right, Slide Up, Spin In, Fade In, Bounce In, Spring, Pop Up, Elastic Rise, Flip In | DIRECT |
| Spin In 2, Dissolve Down (2) | Spin+ZoomIn; Fade+SlideDown | Spin Zoom In, Fade Down | DIRECT |
| Glitch, Glitch Jitter, Glitch Merge, Glitch Lock, Glitch Assemble, Faulty text, Jolt Forward, Flutter, Fault Flip, Blue Text Jolt (10) | Jitter; Jitter+ZoomIn; Jitter+Pop; reveal+Jitter; Jitter+Flicker; Swing; Flip+Jitter | Glitch Twitch, Glitch Jitter, Glitch Zoom, Glitch Lock, Glitch Assemble, Faulty Flicker, Jolt Pop, Flutter Swing, Fault Flip, Text Jolt | DIRECT |
| Karaoke, Type 1, Type 3, Wave in (4) | Fill+Pop; reveal+Travel+Slide; reveal+Travel+Soft; Rise+reveal | Karaoke Word Fill *(exists)*, Word Typewriter *(exists)*, Soft Typewriter, Rising Wave *(exists)* | DIRECT |
| Pixel Gather, Shards Form, Sector Restore, Comb Restore, Magnetic Blocks, Bouncing Letters, Concentrate, Pixel Light Up (8) | reveal+Pop; reveal+Fade; reveal+Slide; Bounce+reveal; ZoomIn+Fade; reveal+Flash | Word Gather, Word Shards, Sector Reveal, Comb Reveal, Block Build, Bouncy Words *(exists)*, Centre Zoom *(exists)*, Word Flash | DIRECT |
| Flip and jump, Flip Verbatim, Throw Out (3) | Flip+Drop; Flip; Drop+Bounce | Flip Jump, Flip In, Throw In | DIRECT |
| Star Build, Crystal Build, Prism Assemble, Crystal Sweep, Glint Sweep, Spark Bar Rise, Star Converge, Gift Light Rise, Golden Spark In, Flower Glow, Spark Gather, Glitter Sweep, Star Stream, Ice Spark, Gold Star Trail, Star Trail, Ember Sweep, Shard Assemble, Glitter Gather, Orange Sparks, Gold Wings, Laurel Glow, Sparkle Trail ×2, Shards Assemble (25 rows, 24 unique) | reveal+Pop / ZoomIn+Shimmer / Fade+Shimmer / Slide+Shimmer / Rise+Shimmer / Pop+Shimmer — **motion skeleton only; sparkle/glow/particle skin dropped in the rename** | Word Build, Crystal Rise, Prism Build, Crystal Sweep, Glint Sweep, Spark Rise, Star Converge, Gift Rise, Golden Rise, Bloom Rise, Spark Gather, Shimmer Sweep, Star Stream, Ice Rise, Gold Trail, Star Trail, Ember Sweep, Shard Build, Glitter Gather, Spark Pop, Wing Pop, Laurel Rise, Shimmer Trail (×2 — keep ONE row, drop the duplicate) | DIRECT |
| Wipe Right, Wipe Up, Wipe Left, Ribbon Unroll, Slat Close (5) | needs NP-2 `wipe` knob (spatial gate, §2) | Wipe Right / Up / Left, Unroll, Slat Close | NEW-PRIMITIVE |
| Blur Wipe Left, Blur to the right, Crystal Wipe, Rust Dust Wipe, Gold Spark Wipe, Blue Glint Wipe (6) | needs NP-2 `wipe` knob; **blur half is impossible and is dropped**, wipe direction + Shimmer is what ships | Wipe Left, Wipe Right, Crystal Wipe, Dust Wipe, Spark Wipe, Glint Wipe | NEW-PRIMITIVE |
| Channel Shift, Color Glitch, Rgb Settle (3) | RGB/channel split IS the effect; no channel ops on titles. Stand-in: Jitter / Jitter+Flash / Jitter+Fade | Jitter Shift, Glitch Flash, Settle Fade | IMPOSSIBLE |
| Golden Particle (1) | particles with no underlying motion; no particle system. Stand-in: Pop+Shimmer | Particle Pop | IMPOSSIBLE |

**In totals: DIRECT 62 · NEW-PRIMITIVE 11 · IMPOSSIBLE 4 = 77 rows.**
Note: ~25 of the 62 DIRECT rows are motion-skeleton ports of
sparkle/glow/particle names — the skeleton is real, the skin is not.

### 1.2 Out — 47 rows

| CapCut names (count) | Cupcat combo | Cupcat honest name | Verdict |
|---|---|---|---|
| Slide Right, Slide Left, Slide Down, Spin Out 1, Dissolve, Dissolve Up, Bounce Out, Spring, Blow Away, Wave out, Roll Out, Fly Out, Pop Down, Elastic Telescopic II, Rotate Out, Hyperzoom, Fade In, Jump Back, Throw Back, Flip Shrink-O, Abstract Spin, Dilute, Float Up, Glitch, Flutter, Flip Verbatim, Trail, Sunset, Vrille, Slingshot, Faulty text (30) | SlideRight/Left/Down; Spin; Fade; Fade+SlideUp; Bounce; Elastic; SlideRight+Fade; Rise/Fade; Spin+Slide; SlideUp; Pop; Elastic; Spin; ZoomOut; Fade; Drop; SlideLeft; Flip+ZoomOut; Spin; Fade; Rise; Jitter; Swing; Flip; Fade+Slide; Fade+ZoomOut; Spin; Elastic+Slide; Jitter | (same names, honest) — Slide Out Right/Left/Down, Spin Out, Fade Out, Fade Up, Bounce Out, Spring Out, Blow Away, Wave Out, Roll Out, Fly Out, Pop Down, Elastic Out, Rotate Out, Hyperzoom, Fade In, Jump Back, Throw Back, Flip Shrink, Abstract Spin, Dilute, Float Up, Glitch Out, Flutter Out, Flip Out, Trail Fade, Sunset Fade, Vrille Spin, Slingshot, Faulty Flicker | DIRECT |
| Ice Rain Fade, Golden Dissolve, Icy Scatter, Icy Spark Fade, Ice Scatter, Neon Collapse, Ink Print, Echo Fade-Out, Gold Shell-Out (9) | Fade+Shimmer; Jitter+Fade; Fade+Jitter; ZoomOut+Shimmer; Pop+Fade; Fade (echo copies dropped); — ice/neon/ink/gold/shell is skin, the exit motion ports | Rain Fade, Golden Fade, Ice Scatter, Spark Fade, Scatter Fade, Collapse, Ink Pop, Echo Fade, Shell Out | DIRECT |
| Blur Erase Left, Blur Erase Right (2) | needs NP-2 `wipe` knob, exit direction; blur dropped | Wipe Erase Left / Right | NEW-PRIMITIVE |
| Green Backspace, Blue Backspace (2) | needs NP-1 `reverse` reveal knob (words leave last-first) | Backspace Out (green/blue dropped — colour is not a motion) | NEW-PRIMITIVE |
| Random Typewriter (1) | needs NP-4 RevealMap permutation (words leave in shuffled order) | Random Typewriter | NEW-PRIMITIVE |
| Upside Down (1) | needs NP-7 `Move::FlipVertical` (stretch_y `cos()` squash) | Flip Down | NEW-PRIMITIVE |
| Ink Blurred (1) | blur IS the exit; no blur channel. Stand-in: Fade | Blur Fade | IMPOSSIBLE |

**Out totals: DIRECT 40 · NEW-PRIMITIVE 6 · IMPOSSIBLE 1 = 47 rows.**

### 1.3 Loop — 89 rows

| CapCut names (count) | Cupcat combo | Cupcat honest name | Verdict |
|---|---|---|---|
| Pulse, Wobble, Wobble 2, Wobble 3, Neon Flicker, Tremble, Dance, Jiggle, Jiggly, Shake, Float, Rotate, Donut, Random Bounce, Pixel Bounce, Text Jump Loop, Jubilant Loop, Font Beats, Heartbeat-family (19) | Pulse; Wiggle/Sway; Flicker (rename, no neon); Jitter; Wiggle+Pulse; Wiggle; Jitter; Float; Spin; Heartbeat | Pulse, Wobble, Wobble 2, Wobble 3, Flicker, Tremble, Dance, Jiggle, Jiggly, Shake, Float, Rotate, Donut Spin, Random Bounce, Pixel Bounce, Text Jump, Jubilant Loop, Beat Pulse | DIRECT |
| Random Flash, Data Distortion, Green Static, Signal Glitch, Rose Jitter, Raster Flicker, Jitter, Static Jitter, Pixel Jitter, Electric Jitter, Aqua Glitch, Amber Glitch, Prism Glitch, Current Fault, Pink Blue Shake, Pink Text Rift, Pink Torn Text, Blue Distortion, Teal Warp, Shout Out, Warped Beats, Jump Pieces, Blocks, Converge, Space Type, Retro Jumps, Flip Neon, Oblique Glide, Scrolling, Space Flip III, Offset Float, Throw Down (32) | Jitter / Flicker / Sway / Pulse / Heartbeat / Drift / Spin+Shimmer — glitch/warp/shake family is all whole-clip dx/dy/rotation/opacity steps, which Jitter/Flicker already are | (same names minus colour words where the colour is the only difference, e.g. "Pink Text Rift" → "Text Rift") | DIRECT |
| Wavy Glow, Blue Scan Glow, Ink Print, Dual Flame Glow, Welding Glow, Blue Flame Glow, Red Liquid Glow, Red Ember Glow, Red Glow Sweep, Gold Glint Pass, Gold Shine Pass, Silver Glow, Satin Glow, Iridescent Glow, Flame Streak, Burning Outline, Arc Flicker, Cyan Flicker, Fire Flicker, Neon Text Warp, Prism Bounce (21) | Shimmer / Flicker / Pulse / Sway+Shimmer / Heartbeat+Shimmer — **glow/flame is skin and is dropped**; the loop motion (shimmer, flicker, swell) ports | Shimmer Glow→"Shimmer Pass", "Flicker", "Pulse" etc. — every name loses the glow/flame word | DIRECT |
| Wave, Wave 2, Wave 3, Super Wavy, Super Wavy 2, Pink Text Wave, Wavy Glow, Seaweed Dance (8) | needs NP-3 `wave` knob (travelling per-word phase; §2). Whole-line bob (Float) is NOT the same effect — do not ship Float under a Wave name | Wave, Wave 2, Wave 3, Super Wavy, Super Wavy 2, Text Wave, Wavy Shimmer, Seaweed Dance | NEW-PRIMITIVE |
| Color Glitch (1) | colour cycling IS the loop; glitch motion ports but the colour does not. Stand-in: Jitter+Flash | Colour Glitch→"Glitch Flash" | IMPOSSIBLE |
| Color Scanlines (1) | colour + scanlines; neither exists on titles. Stand-in: Flicker | Scanline Flicker | IMPOSSIBLE |
| Font Cycle, Font Shock (2) | font is baked at paint time; swapping faces per frame needs re-paint per frame — no such path. No stand-in | — (do not ship) | IMPOSSIBLE |
| Audio Wave (1) | audio-reactive motion; no audio channel in the render path. No honest stand-in (Pulse is not audio-reactive — do not ship it under this name) | — (do not ship) | IMPOSSIBLE |
| 3D Text Flip (1) | true 3D/perspective; Pose is 2D, Flip is a `cos()` squash. Stand-in: Spin | Flat Flip Loop | IMPOSSIBLE |
| Blue Ghosting (1) | ghosting = echo copies; no echo. Stand-in: Jitter+Flicker | Ghost Jitter | IMPOSSIBLE |
| Terminal Cursor (1) | cursor glyph; none exists. Stand-in: Flicker (blink) | Cursor Blink | IMPOSSIBLE |
| Double Outline (1) | a static style, not a loop motion; no animated-outline channel. Stand-in: Pulse | Outline Pulse | IMPOSSIBLE |
| VHS (1) | VHS artefacts (tracking, noise, chromatic) are full-frame video effects, not title motion. Stand-in: Jitter+Flicker | VHS Jitter | IMPOSSIBLE |

**Loop totals: DIRECT 71 · NEW-PRIMITIVE 8 · IMPOSSIBLE 10 = 89 rows.**

### 1.4 Captions — 43 rows (42 unique; "Random Combo" listed twice)

This is the word-level family — the one the user asked to be examined
deeply. Mapping is to the reveal shader first, whole-clip motion
second. **If the browser report shows any of these is whole-line in
CapCut (not per-word), move its row from "reveal knob" to the
whole-clip Move/Cycle in §1.1–1.3.**

| CapCut names (count) | Cupcat mechanism | Cupcat honest name | Verdict |
|---|---|---|---|
| Karaoke Pop (1) | Fill highlight + Pop word fx — **exists**: "Karaoke Word Fill" / "Sing-Along Fill" | Karaoke Word Fill | DIRECT |
| Highlight Slide (1) | Travel highlight + Slide word fx — **exists**: "Highlight Travel" | Highlight Travel | DIRECT |
| Line-by-line Discoloration (1) | Travel highlight (dimming ≈ discoloration; real colour change impossible) | Line Discoloration | DIRECT |
| Bracket Typing, Combo Paste, Text Cluster, Multiline Combo II, Messy Stack (5) | reveal + Slide / Pop / Jitter (words arrive staggered; brackets/stack are styling, not motion) | Bracket Typing, Combo Paste, Text Cluster, Multiline Combo, Messy Stack | DIRECT |
| Color Change & Zoom, Zoom in & Color up (2) | Travel+Pop (colour change dropped — it is not a motion); ZoomIn+Travel | Colour Zoom→"Zoom Pop", "Zoom & Brighten" | DIRECT |
| Flip Discoloration (1) | Flip + Travel (discoloration dropped) | Flip Travel | DIRECT |
| Beats, Big Firm (2) | Heartbeat+reveal; Stomp+Pop | Beat Words, Big Firm | DIRECT |
| Clockwise, Side Insert, Flip, Twist, Expand, Feather, Layered Fade, Background Fade, Slight Stretch, Spin and bounce, Main Subject (11) | Spin; Slide; Flip; Swing/Spin; ZoomIn; soften; Fade+soften; Fade; Squash (per-word stretch impossible — whole-clip only, name must say so); Spin+Bounce whole-clip; Pop | (same names; "Slight Stretch" → "Squash Words" only if the row is whole-clip — confirm against browser report) | DIRECT |
| Green Text, Yellow Shell, Red Stack (3) | **not animations — style presets.** Green fill / yellow plate / red plate are `Title` fields (`color`, `plate`). Ship as text presets in `src/crates/concat/text-presets/`, not library entries | Green Text, Yellow Shell, Red Stack (presets) | DIRECT (preset) |
| Border pop-up Ⅱ, Border pop-up Ⅲ (2) | plate is a static rectangle; per-word border pop impossible. Whole-clip Pop is the stand-in | Border Pop 2 / 3 | DIRECT |
| Ripple, Waveform Sweep (2) | needs NP-3 `wave` knob (per-word travelling phase) | Ripple, Waveform Sweep | NEW-PRIMITIVE |
| Word Shrinking (1) | per-word scale — needs NP-8 RevealMap v2 (hard; §2). **Do not ship a fake** (whole-clip ZoomOut under this name would be a lie) | — (NP-8 only) | NEW-PRIMITIVE |
| Quick Erase (1) | needs NP-1 `reverse` reveal knob | Quick Erase | NEW-PRIMITIVE |
| Random Combo ×2, Random Paste (3 rows) | needs NP-4 RevealMap permutation | Random Combo, Random Paste | NEW-PRIMITIVE |
| Interlace Slide, Cross Combo (2) | needs NP-5 alternating per-word slide direction (parity of RevealMap index) | Interlace Slide, Cross Combo | NEW-PRIMITIVE |
| 2 Plus 1 (1) | needs NP-6 `word_group` (reveal steps in groups of 2, then 1) | 2 Plus 1 | NEW-PRIMITIVE |
| Rotational Color Cast, Iridescence, Graded Swap, End Color Change (4) | colour cast / iridescence / swap / end-colour — colour change IS the effect; the shader brightens/dims only, never recolours. Stand-ins: Spin / Shimmer / Travel+Pop / Fill | Colour Cast→"Rotational Spin", Iridescence→"Shimmer Cast", Graded Swap→"Swap Pop", End Colour→"End Fill" | IMPOSSIBLE |

**Captions totals: DIRECT 29 (incl. 3 presets) · NEW-PRIMITIVE 10 · IMPOSSIBLE 4 = 43 rows.**

### 1.5 Grand totals

| Slot | Rows | DIRECT | NEW-PRIMITIVE | IMPOSSIBLE |
|---|---|---|---|---|
| In | 77 | 62 | 11 | 4 |
| Out | 47 | 40 | 6 | 1 |
| Loop | 89 | 71 | 8 | 10 |
| Captions | 43 | 29 | 10 | 4 |
| **Total** | **256** | **202** | **35** | **19** |

256 rows = 254 unique names (Sparkle Trail and Random Combo each
listed twice). **DIRECT (202) means "mappable to an existing
primitive", not "202 new entries to add"** — a large share already
exists in Cupcat's 116 (Bounce In, Word Typewriter, Karaoke Word Fill,
Bouncy Words, Highlight Travel, …). After mechanical dedup against the
116 (same `(enter, exit, repeat, reveal, highlight, word_fx)` tuple),
expect roughly **60–90 genuinely new combo entries** for Phase 1; the
exact number comes from the dedup script, not from this plan.

## 2. The Captions-tab (word-level) family → reveal knobs

What exists today, and what each CapCut word-effect needs:

| Cupcat knob (exists) | What it does | CapCut effects it already covers |
|---|---|---|
| `highlight` Travel (1) | spoken word brightens ×1.3, spoken words dim to 0.45 alpha | Highlight Slide, Line-by-line Discoloration (dimming ≈ discoloration), Flip Discoloration (with Flip) |
| `highlight` Fill (2) | spoken words stay lit, spoken word brightens — karaoke fill | Karaoke Pop, End Fill (approx — no colour) |
| `soften` (WordFx::Soft) | word fades in over first half of its span | Feather, Layered Fade (with Fade) |
| `flash` (WordFx::Pop) | word fades in with brief ×1.35 brightness flash | Karaoke Pop, Pixel Light Up, Color Change & Zoom (colour dropped) |
| `slide` (WordFx::Slide) | arriving word resamples from ~2% below (pixel resample, edges smear a few frames — known, honest) | Highlight Slide, Bracket Typing, Interlace Slide (single direction only) |
| `progress` + `word_step` | word arrival stepped at word starts (timed from whisper, even otherwise) | every reveal entry; Typewriter family |

**New primitives needed (all in the reveal shader unless noted):**

- **NP-1 `reverse`** — gate flips: a word shows while
  `reveal_order >= 1 - progress` instead of `<= progress`. No map
  change, one `effect.toml` param + one WGSL branch. Covers:
  Green/Blue Backspace, Quick Erase. Smallest shader change — do first.
- **NP-2 `wipe` (+ direction)** — spatial gate instead of word gate:
  show pixels where `uv.x <= progress` (Right), `uv.x >= 1 - progress`
  (Left), `uv.y <= progress` (Up), `uv.y >= 1 - progress` (Down).
  One `effect.toml` param (0 off / 1–4 direction) + WGSL branch; no
  map change. Covers the whole Wipe family + Blur Wipe/Erase (blur
  dropped). Note: wipe and word-reveal are alternative gates — an
  entry uses one or the other, never both at once.
- **NP-3 `wave`** — per-word vertical phase: sample offset
  `dy = A·sin(2π·(word_index·k − progress·laps))`, reading
  `word_index` from the RevealMap value already in the shader.
  One param (amplitude, 0 = off) + WGSL branch. Covers: Wave family
  (Loop), Ripple, Waveform Sweep, Seaweed Dance. Medium.
- **NP-4 RevealMap permutation** — bake-time: `titles.rs` `reveal_of`
  assigns order values in a shuffled word order when the effect param
  `shuffle = 1` (seeded, stable per caption — never random per frame).
  Keys stay timed (word starts); only the *visual* order shuffles.
  Covers: Random Typewriter, Random Combo, Random Paste. Small, but
  touches the bake path — needs the `concat-doc` round-trip test
  treatment (param persisted on the Effect).
- **NP-5 alternating slide direction** — `slide` direction flips by
  RevealMap-index parity (even words rise from below, odd from above,
  or left/right). Reuses the `slide` machinery + one param. Covers:
  Interlace Slide, Cross Combo. Small.
- **NP-6 `word_group`** — quantise the reveal gate to groups of N
  words (`group = 2` → words arrive 2-at-a-time). One param + WGSL
  quantisation of `reveal_order`. Covers: 2 Plus 1 (groups of 2 then
  1 — generalise to a group-size param; the "then 1" tail falls out
  of the last partial group). Small.
- **NP-7 `Move::FlipVertical`** — pure `motion.rs`: `stretch_y =
  cos(travel·π/2)` (mirror of Flip's `stretch_x`). Add to `Move::ALL`,
  `name()`/`parse()`, pose arm + unit tests (same shape as the
  Bounce/Elastic/Stomp tests). Covers: Upside Down, Flip Verbatim
  variants. Smallest pure-motion addition — do before any shader work
  if a motion-only step is wanted.
- **NP-8 per-word scale (RevealMap v2) — HARD, last, optional.** The
  map must carry per-word bounding boxes (second texture, or a small
  uniform array of rects written at bake time) so the shader can
  resample UVs around each word's centre. Touches `titles.rs`
  `reveal_of`, `shader.rs` `RevealMap`, the WGSL, and the effect
  params. Needed only for Word Shrinking and true per-word pop-scale.
  **Do not start this until NP-1–NP-7 are shipped and the user has
  judged them in the built exe** — it is the only item here that
  changes the baked-map format.

**Where new knob values live:** the reveal effect's params are already
persisted on the `Effect` (placement writes them in
`concat-doc/src/commands/project.rs` `reveal_effect[_timed]`), so the
least-invasive home for NP-1/2/3/5/6 values is **the effect params
themselves**, set from the library entry at apply time
(`apply_caption_animation` → `SetCaptionLook` → `project.rs`).
`set_caption_look` re-keys `progress` on restyle — it must be checked
to **preserve the other params** (today it only touches progress keys;
verify, don't assume). Alternative home — new fields on `CaptionLook`
(`concat-doc/src/model/look.rs:110`, the `highlight`/`word_fx`
precedent) + file-format round-trip — is cleaner long-term but a
bigger diff; only take it if the params route proves awkward.
`WordFx` gains no new variant in this plan (Soft/Pop/Slide cover the
shipped word fx; `reverse`/`wipe`/`wave` are reveal-gate modes, not
arrival fx).

## 3. Template-pack design (what the user sees)

**A "CapCut template" in Cupcat terms = a named preset bundle:**
`{ style (font, size, weight, case, fill, stroke, shadow, plate,
tracking) + animation (enter, exit, repeat) + reveal + highlight +
word_fx }`, applied to the whole caption track in one tap. That is
exactly the existing text-preset shape
(`src/crates/concat/text-presets/concat.cc-*/preset.toml` — the
`concat.cc-*` CapCut-parity presets are the format reference) plus
the word-behaviour fields. Two gaps to close for templates:
(a) preset TOML has `animation` + `reveal` keys but **no
`highlight`/`word_fx` keys** — today `preset_word_behaviour()`
(`panes/captions.rs:2306`) maps them by preset id. For new templates
either extend that function by id (quick, no schema change) or add
`highlight`/`word_fx` keys to the TOML + `presets.rs` parsing
(cleaner; small). Recommend the keys — one parsing change, then every
template is self-describing.
(b) Template cards should show the word behaviour (TRAVEL/FILL badge)
the way library rows already do (`highlight: int` on the Slint
`CaptionAnimationEntry`, `lib.rs:687-728`).

**Animations tab — two phases:**
- **Phase 1 (no model change):** the tab stays one library list
  grouped by family; add the new DIRECT combo entries under honest
  families (new families: "Wipe" once NP-2 lands, "Wave" once NP-3
  lands, "Random" once NP-4 lands — do not list a family whose
  primitive doesn't exist yet). Add the 3 Captions-tab style presets
  (Green Text, Yellow Shell, Red Stack) to the Styles/Templates
  browser, not the Animations tab. Every entry keeps the TRAVEL/FILL
  badge where it reveals.
- **Phase 2 (model change — CapCut's four slots):** ⚠️ **DROPPED
  (Part 4, 2026-11-30 — do not implement).** The merge-apply design
  below was written before the third browser pass proved In + Loop +
  Captions do NOT visibly combine in CapCut (In dominates; Loop and
  Captions are suppressed even after the entrance finishes). Cupcat
  keeps ONE animation per caption (its existing model) with
  In / Out / Loop / Captions as four browse tabs to pick one effect
  from; Stream D2 removed the merge machinery
  (`apply_caption_animation_slot`, `merge_slot_pick`, `slot_current`,
  `AnimSlot`). The original Phase 2 text is kept below for the
  record: split the tab into
  **In / Out / Loop / Captions** sub-tabs, each opening with a ⊘ None
  tile (CapCut does this; None = that slot empty). Each sub-tab lists
  only its slot's entries; a pick **merges one slot** into the lane
  look instead of replacing the whole combo (new apply path in
  `studio/inspector.rs`, alongside the existing combo pick — a combo
  pick from the old list sets all four slots at once and keeps
  working). Show the current pick per slot. Keep "Apply to all"
  semantics as today (a pick lands on every caption lane via
  `SetCaptionLook`); per-caption override stays out of scope — one
  look per lane is the architecture, and CapCut's per-segment override
  would need a `styleOverride` field that does not exist.

**Naming rule (standing boundary):** Cupcat's own names, in CapCut's
short verb-first style — never copy CapCut's distinctive strings, and
never ship a name the renderer cannot draw (audit §8 precedent:
Glow→Bright, "3D & Flip"→"Flip & Turn"). Generic motion words
(Slide Up, Bounce In, Pop Up, Fade Out, Wave, Wipe) are fine.
No CapCut assets, fonts, templates or logos are copied — behaviour
only, original implementation.

## 4. Ordered implementation list (smallest risky step first)

0. **Reconcile (§1) against the pending browser report.** Correct
   rows where the report shows per-word vs whole-line differently
   (especially §1.4), and record CapCut's combining rules
   (do In+Loop+Captions stack?). No code. If the report shows a
   Captions-tab effect is whole-line, move its row to §1.1–1.3.
1. **Library-only: DIRECT combo entries.** Add the deduped new
   entries to `CAPTION_ANIMATIONS` (`panes/captions.rs:1067`).
   Deduplicate mechanically against the 116 (no duplicate name, no
   duplicate `(enter, exit, repeat, reveal, highlight, word_fx)`
   tuple — the same check the redo used). No engine change, no shader
   change. Verify: `cargo test -p concat-doc`, `cargo fmt --check`,
   preset harness. **This is the shippable Phase-1 core.**
2. **Template presets.** New TOML files in
   `src/crates/concat/text-presets/` (format reference: the
   `concat.cc-*` presets) for the strongest bundles (e.g. Karaoke Pop
   + Fill, Highlight Slide + Travel, Bounce Words + Travel,
   Wave + Travel once NP-3 lands). Add `highlight`/`word_fx` TOML keys
   + `presets.rs` parsing (or extend `preset_word_behaviour()` by id
   if the keys route stalls). Verify with the preset harness.
3. **NP-7 `Move::FlipVertical`** (`concat-core/src/motion.rs:21` —
   add variant, `ALL`, `name()`/`parse()`, pose arm, unit tests).
   Pure motion, no shader, no bake change. Then its library entries.
4. **NP-1 `reverse`** (effect.toml param + WGSL branch + entry
   plumbing + restyle-preservation check in `project.rs`
   `set_caption_look`). Then Backspace / Quick Erase entries.
   Smallest shader change — proves the knob-plumbing route before
   the bigger ones.
5. **NP-2 `wipe`, NP-6 `word_group`, NP-5 alternating slide, NP-4
   permutation** — one at a time, in that order (wipe is the most
   asked-for family; group/parity/permutation are the smallest).
   Each: `effect.toml` param → WGSL → entry plumbing → library
   entries → `cargo test -p concat-effects --lib` (WGSL compiles
   via naga) + `concat-doc` tests.
6. **NP-3 `wave`.** Same loop as step 5. Then the Wave-family
   entries (Loop + Captions).
7. **Phase 2 — four-slot Animations tab** (§3): ⚠️ **DROPPED
   (Part 4) — merge-apply path removed by Stream D2; the four
   sub-tabs + None tiles + TRAVEL/FILL badges stay as BROWSE tabs
   picking ONE animation per caption.** Original text kept for the
   record: per-slot entry lists,
   merge-apply path (`inspector.rs`), Slint sub-tabs + None tiles +
   per-slot current indicator, TRAVEL/FILL badges on Captions rows.
   Keep combo picks working. This is the biggest UI/model step —
   do it only after steps 1–6 are in the built exe and judged.
8. **NP-8 per-word scale (RevealMap v2)** — only if the user judges
   steps 1–7 insufficient for Word Shrinking / true per-word pop.
   Changes the baked-map format; needs new round-trip tests.
9. **Build #10 via the established route only:** browser push to
   `promptcrate/Concat` branch `cupcat-rename-anim` → Actions →
   `build-app.yml` Run workflow → watch cron (30 min, downloads the
   Windows artifact, verifies size + SHA-256, uploads to Drive,
   delivers the link). **Do not attempt a local full build** (6 GB
   RAM, ort-sys blocked — the GitHub build is the only full
   typecheck). In the built exe, verify by walking the user's path:
   generate captions → Animations tab → pick a Travel entry, a Fill
   entry, a Wipe entry → play and watch words arrive; check the
   TRAVEL/FILL badges render and the Rail layout survived.

## 5. Explicitly out of scope (IMPOSSIBLE — do not attempt)

Real blur (no blur channel on `Title`/`TitleStyle`/`Pose`); text
glow/neon (no glow field — Bright family is motion + bright colours
only); per-word accent colour / colour flip / colour cycling (the
shader brightens/dims, never recolours; `TextRun.color` is static and
baked); particles/sparkles/embers/glitter/gold dust (no particle
system); true 3D/perspective (Pose is 2D; Flip is a `cos()` squash);
per-letter/per-character animation (no `LetterRect` map — RevealMap is
`WordRect`s only); font cycling/shock (font baked at paint time);
audio-reactive motion (no audio channel in render); RGB/channel split;
gradient text (single fill colour); animated tracking/stroke/plate;
cursor glyph. Each IMPOSSIBLE row in §1 names its honest stand-in —
ship the stand-in under an honest name, never under CapCut's name.

## 6. Open questions (for the browser report, not for guessing)

- Which Captions-tab effects are per-word vs whole-line in CapCut's
  actual playback (small preview made Karaoke Pop unreadable
  firsthand)? Rows in §1.4 assume per-word; correct them if wrong.
- Do In + Loop + Captions stack on one caption in CapCut, or does one
  replace another? (Decides whether Phase 2's merge-apply matches
  CapCut or is Cupcat-only.)
- Does "Apply to all" in CapCut's Animation popup change every
  caption, or only the selected lane's? (Cupcat already applies
  lane-wide; confirm the parity claim before promising it.)
- Word Shrinking's exact motion (spoken word shrinks, or unspoken
  words shrink?) — decides NP-8's resample direction, if NP-8 is
  ever built.
- Any duration control on the desktop app (web has none)? If desktop
  has one, Cupcat's fixed proportional timing (§0) is a deliberate
  difference to state, not a gap to close silently.

## 7. Part 3 reconciliation (2026-11-30) — browser report landed

Source: `CAPCUT-FIRSTHAND-ANALYSIS.md` Part 3 (second-pass deep
observation, signed-in session the user left active). The "Pending
input" paragraph above is now closed — the report LANDED. What
changes:

**Corrected counts.** In ~110 (was 77), Out ~70 (was 47), Loop ~89
(unchanged), Captions 66 effects + None tile (was 43 rows; exact grid
count 67 incl. None — the report's "~69" was approximate). New grand
total ≈ 335 rows, not 256. The In/Out extra names (~32 In, ~23 Out)
were counted but NOT individually listed in Part 3 — do not invent
library entries for unlisted names; Stream A adds only mappable
entries from the known lists.

**Duration controls EXIST — §0's "CapCut has no duration control
either" is WRONG and is corrected here.** Animation popup bottom row:
"In and out motion duration" (default 0.5 s, spinbutton + slider,
persists once set) + "Loop duration" (default 0.5 s, one loop cycle).
**Set-after-tile rule:** setting the duration BEFORE clicking a tile
is reset by the tile click (back to 0.5 s); setting it AFTER the tile
sticks. This is now a Cupcat feature gap to close (Stream D), and
open question 5 above is answered for the web (desktop still
unknown).

**Combination rule (observed).** In + Loop + Captions store one pick
per sub-tab on the same caption, but at the caption START the In
effect dominates — the Captions colour change did not show at the
start in the combined state (Pulse Loop + End Color Change Captions
+ Type 1 In: "pop" white at 0.5 s, where End Color Change alone
showed it yellow). The 4-slot merge-apply design must respect this
ordering: In entrance first, then the Captions word progression,
Loop throughout.

**Green/yellow active-word COLOUR stays IMPOSSIBLE** (no per-word
colour channel — shader brightens ×1.3 / dims to 0.45 alpha only).
Observed: active word GREEN (Karaoke Pop, Word Shrinking, Zoom in &
Color up — enlarged + bright green), active line YELLOW
(Line-by-line Discoloration), final word YELLOW (End Color Change),
whole caption YELLOW (Color Change & Zoom). The portable parts are
motion + pop + zoom + brighten/dim; every colour half is IMPOSSIBLE
with a brighten stand-in, named honestly.

**Observed behaviours that settle §1.4 rows:** Karaoke Pop
word-by-word green+pop; Zoom in & Color up word-by-word green+zoom;
Word Shrinking word-by-word, only active word shown, shrinks as used
up (shrink half = NP-8, still hard/optional); Bracket Typing
word-by-word, current word in `[ word ]` (brackets = per-word frame,
IMPOSSIBLE; typing motion = word reveal, DIRECT); Line-by-line
Discoloration LINE-by-line yellow (colour IMPOSSIBLE; brightness-only
per-line = NEW-PRIMITIVE `line_step`); End Color Change final word
yellow; Color Change & Zoom WHOLE-LINE yellow+zoom (scope corrected
from word-by-word); Flip Discoloration word-by-word (flip half =
NP `WordFx::Flip`; colour half IMPOSSIBLE); Iridescence single word
at a time, others hidden, cycling irregularly (rainbow sheen stays
IMPOSSIBLE); Type 1/3 per-LETTER typewriter (per-letter stays
IMPOSSIBLE — Cupcat typewriter is word-level; ship it honestly as
word typewriter); Wave in word-by-word; Bouncing Letters per-LETTER
(per-letter IMPOSSIBLE; word-level bounce is the honest stand-in);
Neon Flicker cyan/blue glow (glow IMPOSSIBLE; Flicker is the
stand-in); Font Cycle (font swap IMPOSSIBLE); Audio Wave
(audio-reactive IMPOSSIBLE); 3D Text Flip (true 3D IMPOSSIBLE;
Flat Flip is the stand-in). **Out exits stay name-derived only**
(unobserved in playback — flag them as such).

**New Captions names (Part 3 inventory, not in the 42):** Zoom Out,
Spring, Bounce Out, Shine II, Ripple II, Border Pops Up, Typing,
Verbatim Color, Highlighting, Teleportation, Underscore, Multi
Fonts, Shimmer, Glitch Shift, Word Zoom, Flashback, Verbatim Color
II, Caption Scroll, Color Overlay, Word Amplification II, Shake left
and right, Phrase Zoom in, Copybook, Multiline Combo. Quick verdicts
(full list in `CAPCUT-CAPTIONS-TAB-SPEC.md` §46): DIRECT 14 (Zoom
Out, Spring, Bounce Out, Shine II→Shimmer stand-in, Typing,
Highlighting, Teleportation→Word Jump, Shimmer, Glitch Shift→Jitter,
Word Zoom, Flashback, Caption Scroll, Word Amplification II, Shake
left and right, Phrase Zoom in), NEW-PRIMITIVE 2 (Ripple II→wave,
Multiline Combo→line_step), IMPOSSIBLE 6 (Border Pops Up, Verbatim
Color, Underscore, Multi Fonts, Verbatim Color II, Color Overlay),
Copybook is a style preset, not an animation.

**Auto captions — 3 tries, ZERO captions.** Generate ran to 10–14%
then back to idle, no captions, no error (account showed ✦ 0
credits; reason UNCONFIRMED). **Update 17:34 — user says the video
had NO voice, which would explain zero captions; cause now
UNDECIDED pending a third browser pass verifying audio on the
timeline clips and retrying Generate on a clip with speech. Do not
finalize any verdict depending on the auto-captions failure cause.**
The port does not depend on auto
captions — Cupcat's local whisper path already returns word timings.

## 8. Part 4 reconciliation (2026-11-30) — third browser report, hold LIFTED

Source: `CAPCUT-FIRSTHAND-ANALYSIS.md` Part 4 (third-pass deep dive,
all 67 Captions entries tested one by one on the 10-word caption
"Watch this pop and see how the words come alive", 9 s, ~0.9 s/word).
The hold from §7 is LIFTED — Captions-tab verdicts may now be
finalised against Part 4.

**Voice: the "no voice" explanation does NOT hold.** The clips were
LISTENED to — clear spoken English (woman's voiceover + man's voice).
Auto captions retried on a verified-speech clip: **FOURTH zero
result**, no error. Reason still UNCONFIRMED (✦ 0 credits shown;
silent Pro/credit gating or ASR failure are hypotheses only).
Cupcat's local whisper path is unaffected — nothing changes there.

**Counts corrected again: ~69 → 67** (66 effects + None tile — the
exact Part 4 grid count; §7's "~69" was approximate). In ~110,
Out ~70, Loop ~89 unchanged.

**Highlight colours CONFIRMED (fixed by the effect; no user-facing
control exists):** YELLOW — Yellow Shell, Verbatim Color, Verbatim
Color II, Highlighting, Interlace Slide, Cross Combo, Random Paste,
Combo Paste, End Color Change, Word Zoom, Color Change & Zoom.
GREEN — Karaoke Pop, Text Cluster, Word Shrinking, Green Text, Zoom
in & Color up. TEAL/CYAN background — Border pop-up Ⅱ, Border Pops
Up. PURPLE/MAGENTA background — Border pop-up Ⅲ, Background Fade.
The colour half of every one of these stays IMPOSSIBLE in Cupcat
(no per-word colour channel) — port motion/pop/zoom/shrink/typing/
brighten only, with honest stand-ins.

**Highlight Slide RESOLVED:** a dark/black background bar slides
left to right; words under it are white-on-black. It is NOT a
travelling bright word. Cupcat has no per-word sliding bar — the
Travel+Slide preset is a stand-in only; a wipe-based library entry
would be closer (open item, not built in Build #10).

**Scope corrections from Part 4:** Twist is WHOLE-LINE (text
twisted at an angle) — flips from IMPOSSIBLE (per-word) to a
whole-line stand-in. Color Change & Zoom is PROGRESSIVE
word-by-word (words in progress yellow+zoom, earlier white/normal)
— not whole-line-at-once. Typing is PER-LETTER on a black
background box (Cupcat typewriter stays word-level; black plate is
expressible). End Color Change's "end" (last word of caption vs of
line) still unresolved. Rotational Color Cast showed NO distinct
colour change (plain white text at this preview size).

**COMBINATION — DESIGN CHANGE (the big one).** In (Type 1) + Loop
(Neon Flicker) + Captions (End Color Change) on one caption, watched
across the FULL caption: they do NOT visibly combine. Plain white at
~23% and at the caption end; no neon cyan, last word white not
yellow. The In effect dominates and Loop + Captions are suppressed
even after the In entrance finishes. **The 4-slot merge-apply
design (Phase 2, §3) is DROPPED entirely.** Cupcat keeps ONE
animation per caption (its existing model) with In/Out/Loop/Captions
as four browse tabs to pick one effect from — that matches CapCut's
observed behaviour better than a merge. Stream D2 removes the
merge-apply machinery (apply_caption_animation_slot, merge_slot_pick,
slot_current, AnimSlot, per-slot current state); duration controls
and the four browse tabs stay.
