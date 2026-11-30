# CapCut "Captions" Tab — Full Spec → Cupcat Mapping (42 effects)

**Status:** merged from 5 parallel slices (`captions-tab-slices/slice-1.md` … `slice-5.md`),
2026-11-30. No code edited. This spec is the Captions-tab half of the CapCut
animation port; the overall port plan is a separate document by another agent.

**Sources:** `CAPCUT-FIRSTHAND-ANALYSIS.md` §3 (Captions tab ≈ 42 named effects;
only the names were observed firsthand — no Captions effect except Karaoke Pop
was ever applied or played, and even that showed no distinguishable per-word
motion at preview size), `CAPCUT-CAPTION-SPEC.md` (§2 word highlight, §4
animation model), `CAPTION-PRIMITIVES-NOTES.md` (§§2–7 engine limits and
reveal knobs).

**Cupcat engine as found:** library `CAPTION_ANIMATIONS`, 116 entries, in
`src/crates/concat/src/panes/captions.rs`; 17 `Move` + 11 `Cycle` in
`src/crates/concat-core/src/motion.rs`; reveal shader
`src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl` +
`effect.toml` with knobs `progress / word_step / highlight (0 Off / 1 Travel /
2 Fill) / soften / slide / flash`; word timings + `CaptionLook.highlight /
word_fx` and `TitleStyle.plate` in `src/crates/concat-doc/src/model/look.rs`;
`RevealMap` encoding in `src/crates/concat-core/src/shader.rs`.

**Standing engine limits (apply to every verdict):** a caption title is baked
once to a static PNG and moved by a single whole-picture `Pose` — no per-word
independent transform (no per-word scale / position / rotation as an object);
the reveal shader can only brighten (×1.3) / dim (0.45 alpha) per word, never
recolour it; no real blur, no glow, no true 3D (Flip is a 2D `cos()` squash);
no per-word accent colour, no per-word pill background, no per-character
animation, no animated tracking/stroke/plate, no gradient text.

**Honesty banner — read first:** a separate browser observation of these
effects is still running and its report is NOT yet folded in. Every behaviour
line below is derived from the effect's name + the spec + the firsthand
analysis, and is marked **VERIFY vs browser report**. Nothing here is claimed
as observed firsthand. Where a name admits two readings, the verdict is given
for the primary reading and the alternate reading's verdict is noted, so the
browser report can flip it cleanly (see §44, the flip register).

## Totals

| Verdict | Count |
|---|---|
| DIRECT (existing primitive / library entry) | 12 |
| NEW-PRIMITIVE (one new reveal knob / `WordFx` / model field) | 15 |
| IMPOSSIBLE (honest engine limit) | 15 |
| **Total** | **42** |

## Header table — effect / scope / verdict

| # | Effect | Scope | Cupcat verdict |
|---|---|---|---|
| 1 | Rotational Color Cast | word-by-word | IMPOSSIBLE |
| 2 | Iridescence | whole line | IMPOSSIBLE |
| 3 | Ripple | word-by-word | NEW-PRIMITIVE (`ripple`) |
| 4 | Flip Discoloration | word-by-word | IMPOSSIBLE as named (colour); flip half NEW-PRIMITIVE (`WordFx::Flip`) — Part 3 §46.1 |
| 5 | Messy Stack | word-by-word | IMPOSSIBLE |
| 6 | Waveform Sweep | word-by-word | DIRECT — "Highlight Travel" / "Sing-Along Fill" |
| 7 | Yellow Shell | whole line plate + word reveal | DIRECT — yellow `plate` + "Word Fade" |
| 8 | Red Stack | word-by-word | NEW-PRIMITIVE (`stack`) |
| 9 | Text Cluster | word-by-word | NEW-PRIMITIVE (`scatter`) |
| 10 | Beats | word-by-word | DIRECT — "Active Word Pulse" |
| 11 | Big Firm | word-by-word | DIRECT — "Word Zoom" |
| 12 | Random Combo | word-by-word | NEW-PRIMITIVE (`combo` / `WordFx::Combo`) |
| 13 | Clockwise | word-by-word | IMPOSSIBLE |
| 14 | Main Subject | semantic word(s) | IMPOSSIBLE |
| 15 | Interlace Slide | word-by-word | NEW-PRIMITIVE (`interlace`) |
| 16 | Side Insert | word-by-word | NEW-PRIMITIVE (`side`) |
| 17 | Flip | word-by-word | NEW-PRIMITIVE (`WordFx::Flip`) |
| 18 | Layered Fade | word-by-word | DIRECT — "Word Fade" |
| 19 | 2 Plus 1 | grouped words (2,1) | NEW-PRIMITIVE (`word_group`) |
| 20 | Cross Combo | word-by-word | NEW-PRIMITIVE (`WordFx::Cross` / `cross_slide`) |
| 21 | Graded Swap | word-by-word | IMPOSSIBLE |
| 22 | Highlight Slide | word-by-word | DIRECT — "Highlight Travel" |
| 23 | Random Paste | word-by-word, shuffled order | NEW-PRIMITIVE (`shuffle`) |
| 24 | Combo Paste | word-by-word | NEW-PRIMITIVE (combined `WordFx` Pop+Slide) |
| 25 | Quick Erase | exit, reverse word order | NEW-PRIMITIVE (`erase`) |
| 26 | Bracket Typing | word-by-word | DIRECT (typing via word reveal); bracket frame IMPOSSIBLE — Part 3 §46.1 |
| 27 | Feather | word-by-word | DIRECT — "Word Fade" (`soften`) |
| 28 | Expand | whole line or word | DIRECT — "Zoom In" / "Word Zoom" |
| 29 | Line-by-line Discoloration | line-by-line | IMPOSSIBLE as named (colour); brightness-only per-line NEW-PRIMITIVE (`line_step`) — Part 3 §46.1 |
| 30 | Karaoke Pop | word-by-word | DIRECT — "Word Pop" / "Karaoke Word Fill" |
| 31 | Green Text | word/line | IMPOSSIBLE |
| 32 | End Color Change | end of caption | IMPOSSIBLE |
| 33 | Color Change & Zoom | whole line (Part 3: both lines yellow + zoom at once) | IMPOSSIBLE as named (colour); zoom+brighten DIRECT — Part 3 §46.1 |
| 34 | Word Shrinking | word-by-word | IMPOSSIBLE (shrink half, NP-8); single-active-word reveal DIRECT — Part 3 §46.1 |
| 35 | Twist | word-by-word | IMPOSSIBLE |
| 36 | Multiline Combo II | line-by-line | NEW-PRIMITIVE (`line_step`) |
| 37 | Border pop-up Ⅱ | per-word (presumed) | IMPOSSIBLE |
| 38 | Border pop-up Ⅲ | per-word (presumed) | IMPOSSIBLE |
| 39 | Background Fade | whole line | NEW-PRIMITIVE (`plate_opacity`) |
| 40 | Slight Stretch | whole line | DIRECT — "Liquid Stretch" (`Move::Squash`) |
| 41 | Spin and bounce | whole line | DIRECT — new `Spin` + `Bounce` tuple |
| 42 | Zoom in & Color up | word-by-word (presumed) | DIRECT (ZoomIn + Travel + flash; colour IMPOSSIBLE) — Part 3 §46.1 |

## New-primitive shopping list (deduplicated — 15 verdicts, 14 knobs)

All in `concat.caption-reveal` (`effect.wgsl` + `effect.toml`) unless noted;
each also needs a `WordFx`/`CaptionLook` field (`look.rs`) + one library entry
(`panes/captions.rs`).

| Knob | Effects it serves | Mechanism |
|---|---|---|
| `ripple` | 3 Ripple | travelling sine sample-offset across words (same resample as `slide`) |
| `stack` | 8 Red Stack | arrival offset proportional to word order (later words start further up) |
| `scatter` | 9 Text Cluster | per-word seeded 2D offset decaying to zero over arrival span |
| `combo` / `WordFx::Combo` | 12 Random Combo | seeded random arrival shape per word from {soften, slide, flash} |
| `interlace` | 15 Interlace Slide | horizontal offset, direction flips by word-index parity |
| `side` | 16 Side Insert | per-word horizontal slide-in (existing `slide` is vertical-only) |
| `WordFx::Flip` / `flip` | 17 Flip | per-word `cos()` squash, mirroring `Move::Flip` per word |
| `word_group` | 19 2 Plus 1 | quantise `progress` to group boundaries (e.g. 2,1 repeating) |
| `cross_slide` / `WordFx::Cross` | 20 Cross Combo | alternating per-word slide direction (extends `slide`) |
| `shuffle` | 23 Random Paste | seeded permutation of reveal order (entrance only) |
| combined `WordFx` (Pop+Slide) | 24 Combo Paste | `flash` + `slide` together on one word (`WordFx` is a single enum today) |
| `erase` | 25 Quick Erase | reverse reveal at exit: `progress` 1 → 0, words hide in reverse order |
| `char_step` | 26 Bracket Typing | re-encode `RevealMap` per character instead of per word |
| `line_step` | 36 Multiline Combo II (and 29 if brightness-only) | gate `progress` at line boundaries; `RevealMap` needs a per-word line index |
| `plate_opacity` | 39 Background Fade | animated 0–1 opacity on the existing static plate layer |

---

## Per-effect blocks

### 1. Rotational Color Cast — IMPOSSIBLE

(a) Visible behaviour — **VERIFY vs browser report.** Word-by-word (Captions
tab is the mostly word-level family). Each word rotates/spins into place as
it is spoken, while its colour shifts through a rotating cast/tint (hue
sweep) across the phrase. Runs for the whole caption duration, stepping at
word starts.
(b) **IMPOSSIBLE.** Two halves, both blocked: per-word rotation is a
per-word independent transform — titles are baked once to a static PNG and
motion is one `Pose` for the whole picture; and per-word colour change is a
per-word accent colour — the reveal shader can only brighten (×1.3) and dim
(0.45 alpha), not recolour. Salvageable halves are not the effect:
whole-line `Move::Spin` / `Cycle::Spin` rotates the entire line at once, and
`Cycle::Shimmer` is a brightness ripple only (≤12% opacity), with no hue.
(c) Touches: `src/crates/concat-core/src/motion.rs` (`Move::Spin`,
`Cycle::Spin` — whole-clip only, not per-word);
`src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`
(`highlight` — brighten/dim only, no colour channel). No new knob can fix
the per-word rotation half.

### 2. Iridescence — IMPOSSIBLE

(a) Visible behaviour — **VERIFY vs browser report.** Whole line at once,
not word-by-word: a rainbow / prismatic sheen plays across the text —
colours shifting through the spectrum — for the whole caption duration,
probably as a slow travelling band rather than a one-shot entrance.
(b) **IMPOSSIBLE.** Iridescence is a multi-colour gradient/hue sheen on the
glyphs. Cupcat has no gradient text and no hue channel. Closest existing
behaviour, `Cycle::Shimmer` ("Shimmer Fade" entry) and the reveal `flash`,
are brightness-only ripples on a single fill colour; a brightness ripple on
white text is nearly invisible, and neither can produce a rainbow.
(c) Touches: `src/crates/concat-core/src/motion.rs` (`Cycle::Shimmer`);
`src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`
(`flash` — brightness only). A hue/gradient text channel does not exist
anywhere in `Title` / `TitleStyle`
(`src/crates/concat-doc/src/model/look.rs`).

### 3. Ripple — NEW-PRIMITIVE (`ripple`)

(a) Visible behaviour — **VERIFY vs browser report.** One word at a time, in
speech order: a wave travels across the phrase — each word rises and settles
in turn as the wavefront reaches it, like a ripple running left to right.
Runs for the whole caption duration (or as a travelling wave on arrival).
(b) **NEW-PRIMITIVE** — new reveal knob `ripple` in `concat.caption-reveal`.
How it works: same mechanism as the existing `slide` knob (per-word pixel
resample driven by `progress` and the word's reveal order), but the vertical
sample offset is a sine of (word order + `progress`), so the offset peaks
travel across the words instead of every word rising identically on arrival;
amplitude ~2% of frame height, matching `slide`'s scale, so edges smear no
worse than `slide` already does. Whole-line `Cycle::Wiggle` is not this — it
rocks the entire baked picture, with no travelling phase across words.
(c) Touches: `src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`
+ `effect.toml` (new `ripple` param, alongside `slide`); new library entry
in `src/crates/concat/src/panes/captions.rs` (`CAPTION_ANIMATIONS`, reveal +
`highlight: Travel`).

### 4. Flip Discoloration — IMPOSSIBLE

(a) Visible behaviour — **VERIFY vs browser report.** One word at a time:
each word flips over (card-flip) as it is spoken and lands in a different
colour than it started — the "discoloration" is the colour change on the
flip. Runs word-by-word for the whole caption duration.
(b) **IMPOSSIBLE.** Both halves blocked per word: a word flipping as an
object is a per-word independent transform (baked title, one `Pose`), and
the colour change is a per-word accent colour (shader brightens/dims only,
no recolour). Existing `Move::Flip` ("Flip Up" entry) is a whole-line 2D
`cos()` squash (`motion.rs`), not a per-word flip, and it changes no colour.
(c) Touches: `src/crates/concat-core/src/motion.rs` (`Move::Flip` —
whole-clip, `stretch_x = cos(...)`);
`src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`
(`highlight` — no colour channel). Neither file has a per-word path.

### 5. Messy Stack — IMPOSSIBLE

(a) Visible behaviour — **VERIFY vs browser report.** One word at a time:
words arrive and land in a messy pile — each at a slightly different offset
and tilt, scattered/rotated rather than on the baseline, as if tossed into
a stack. Runs word-by-word for the whole caption duration; the mess is the
look, not a single entrance.
(b) **IMPOSSIBLE.** Per-word scattered offsets *and* per-word rotation are
both per-word independent transforms; the engine has one `Pose` for the
whole baked picture, and the shader's only per-word displacement is the
vertical `slide` resample (~2%, no rotation, edges smear). A "messy" pile
needs each word rotated and offset independently, which no knob does.
(c) Touches: `src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`
(`slide` — vertical-only resample, the only per-word displacement in the
engine); `src/crates/concat-core/src/motion.rs` (`Move`/`Cycle` — all
whole-picture). No file holds per-word position/rotation.

### 6. Waveform Sweep — DIRECT

(a) Visible behaviour — **VERIFY vs browser report.** One word at a time, in
speech order: a bright band/sweep travels across the phrase like a waveform
or audio level — the word under the sweep lights up, the rest sit muted —
stepping at word starts for the whole caption duration.
(b) **DIRECT** — reveal `highlight: Travel` (or `Fill` if spoken words stay
lit — **VERIFY vs browser report** which one) with `word_fx: Pop`
(`flash`). That is exactly the travelling bright-word + dimmed-rest sweep
the shader already does: active word ×1.3 brighten, already-spoken words
0.45 alpha (`effect.wgsl`). Existing library entries "Highlight Travel"
and "Sing-Along Fill" (`CAPTION_ANIMATIONS`, family "Karaoke & Highlight")
are this behaviour. Caveat: on white text the brighten is near-invisible
and the sweep reads mostly as dimming — same limit as CapCut's own fill
(whole-line recolour only, no per-word accent colour).
(c) Touches: `src/crates/concat/src/panes/captions.rs`
(`CAPTION_ANIMATIONS` — "Highlight Travel" / "Sing-Along Fill");
`src/crates/concat-effects/packages/concat.caption-reveal/effect.toml`
(`highlight`, `flash` knobs). No new code needed if the sweep is
word-stepped; if the browser report shows a smooth band *independent* of
word boundaries, re-decide to NEW-PRIMITIVE (a `sweep` position knob).

### 7. Yellow Shell — DIRECT

(a) Visible behaviour — **VERIFY vs browser report.** Whole line at once:
the caption sits inside a yellow shell — a solid yellow rounded plate/box
behind the text — for the whole caption duration; the words themselves
arrive word-by-word (plain reveal) inside it. The shell is a static look,
not a motion.
(b) **DIRECT** — `TitleStyle.plate: Option<Color>` set to yellow, plus a
plain word-by-word reveal (`highlight: Travel`, `word_fx: Soft` — e.g. the
"Word Fade" entry). The plate is already a per-title rounded rectangle
with padding/radius; yellow is just a colour value, and the reveal shader
never displaces plate pixels (they hold 1.0 in the reveal map).
(c) Touches: `src/crates/concat-doc/src/model/look.rs`
(`TitleStyle.plate`, `plate_padding_x/y`, `plate_radius`);
`src/crates/concat/src/panes/captions.rs` ("Word Fade" entry).
**VERIFY vs browser report:** if the shell itself animates (grows, wipes,
or wraps each word separately rather than one plate for the line),
re-decide to NEW-PRIMITIVE (animated/per-word plate knob).

### 8. Red Stack — NEW-PRIMITIVE (`stack`)

(a) Visible behaviour — **VERIFY vs browser report.** One word at a time:
words arrive in red and stack down into place one after another — each new
word drops from a stacked offset above its resting position and settles,
so the phrase visibly accumulates as a stack. Runs word-by-word for the
whole caption duration. (The "red" is the fill colour; the "stack" is the
stepped drop-in arrival.)
(b) **NEW-PRIMITIVE** — new reveal knob `stack` in `concat.caption-reveal`.
How it works: same per-word resample mechanism as `slide`, but the sample
offset on arrival is proportional to the word's reveal order (later words
start further up), so words drop from a stacked pile into place in speech
order, settling as `age` goes 0 → 1; red comes free as the existing fill
colour (no new colour channel needed). Distinct from `slide`, where every
word rises the same ~2%.
(c) Touches: `src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`
+ `effect.toml` (new `stack` param, alongside `slide`); new library entry
in `src/crates/concat/src/panes/captions.rs` (`CAPTION_ANIMATIONS`, reveal +
`highlight: Travel`, red fill via the preset). **VERIFY vs browser
report:** if "stack" instead means offset red duplicate layers/copies
behind each word (an extruded stack), this flips to IMPOSSIBLE — the engine
has no multi-layer/duplicate text render.

---

### 9. Text Cluster — NEW-PRIMITIVE (`scatter`)

(a) Visible behaviour — **VERIFY vs browser report:** words of the phrase
arrive from scattered offsets and converge/cluster together into their
resting places on the line, staggered word by word as spoken; once in place
the line sits still. Word-at-a-time arrival, motion = converge-from-scatter
(not a single shared direction); no colour/size change implied by the name;
runs once per word arrival, for the whole caption duration (highlight may
travel with it).
(b) **NEW-PRIMITIVE** — new reveal knob `scatter` in the
`concat.caption-reveal` shader: per-word 2D offset (dx, dy) from a seeded
pseudo-random spread, decaying to zero over that word's arrival span (same
pixel-resample mechanism as the existing `slide` knob, which is vertical-only
and uniform). Whole-clip `Move`s cannot do it: they move the entire baked
picture, not each word from its own offset.
(c) Touches: `src/crates/concat-effects/packages/concat.caption-reveal/effect.toml`
(add `scatter` param) + `effect.wgsl` (per-word offset by word index,
seeded) + `src/crates/concat-doc/src/model/look.rs` (`WordFx`/
`CaptionLook` field) + one library entry in
`src/crates/concat/src/panes/captions.rs`.

### 10. Beats — DIRECT

(a) Visible behaviour — **VERIFY vs browser report:** each word pops /
pulses in rhythm as it is spoken, like a beat — word-at-a-time arrival
with a short scale/brightness pulse on the spoken word, the rest of the
phrase quiet; runs for the whole caption duration (one pulse per word, not
a single entrance). No colour change implied.
(b) **DIRECT** — "Active Word Pulse" (`panes/captions.rs`): enter Fade,
repeat `Cycle::Heartbeat` (two quick beats, then rest), `reveal: true`,
`highlight: WordHighlight::Travel`, `word_fx: WordFx::Pop` (arrival
brightness flash, up to ×1.35). The word-locked arrival flash + Travel
dimming is the beat. Caveat: if the browser report shows the pulse is
locked to the *music* tempo (beat detection) rather than to word starts,
that part is NOT covered — Cupcat has no beat/audio-tempo input — and the
verdict becomes NEW-PRIMITIVE (beat-clock input) at minimum.
(c) Touches: no change; existing entry "Active Word Pulse" in
`src/crates/concat/src/panes/captions.rs`; knobs already in
`src/crates/concat-effects/packages/concat.caption-reveal/effect.toml`
(`highlight`, `flash`) and `src/crates/concat-core/src/motion.rs`
(`Cycle::Heartbeat`).

### 11. Big Firm — DIRECT

(a) Visible behaviour — **VERIFY vs browser report:** each word lands big
and firm — word-at-a-time arrival at large scale settling cleanly to
resting size with no wobble/ringing (a solid, confident landing, not a
bouncy one); the phrase stays put once landed; runs once per word arrival.
No colour change implied by the name. **VERIFY vs browser report:** whether
"big" also means the word stays larger than its neighbours after landing.
(b) **DIRECT** — "Word Zoom" (`panes/captions.rs`): enter `Move::ZoomIn`,
`reveal: true`, `highlight: WordHighlight::Travel`, `word_fx: WordFx::Pop`
(arrival flash, no bounce/ring). If the VERIFY line above turns out true —
words persist at a larger size than neighbours — that part is **IMPOSSIBLE**
(no per-word scale; baked title, one `Pose` for the whole picture) and only
the arrival itself stays DIRECT.
(c) Touches: no change; existing entry "Word Zoom" in
`src/crates/concat/src/panes/captions.rs`; `Move::ZoomIn` in
`src/crates/concat-core/src/motion.rs`.

### 12. Random Combo — NEW-PRIMITIVE (`combo` / `WordFx::Combo`)

(a) Visible behaviour — **VERIFY vs browser report:** each word (or each
caption) arrives with a *different* randomly chosen treatment — e.g. one
word pops, the next slides, the next fades — a shuffled combination of the
other arrival styles, re-rolled per caption. Word-at-a-time; motion varies
per word; runs once per word arrival. (CapCut lists "Random Combo" twice in
the Captions tab, likely two variants — **VERIFY vs browser report**.)
(b) **NEW-PRIMITIVE** — new `WordFx::Combo` / reveal knob `combo`: on each
word's arrival, pick its arrival shape pseudo-randomly (seeded per caption,
so playback is stable) from the existing set {`soften`, `slide`, `flash`} —
and, per segment, optionally a random whole-clip `Move` enter. Library
entries today are fixed (enter, exit, repeat, reveal, highlight, word_fx)
tuples; nothing randomises per word or per segment.
(c) Touches: `src/crates/concat-effects/packages/concat.caption-reveal/effect.toml`
(add `combo` param) + `effect.wgsl` (per-word branch by seeded index) +
`src/crates/concat-doc/src/model/look.rs` (new `WordFx` variant) + new
library entry/entries in `src/crates/concat/src/panes/captions.rs`.

### 13. Clockwise — IMPOSSIBLE

(a) Visible behaviour — **VERIFY vs browser report:** each word rotates in
clockwise as it arrives — word-at-a-time, motion = clockwise rotation into
its resting orientation (likely with a fade/scale), then still; runs once
per word arrival. The Captions tab is the word-level family, so the rotation
is read as per-word, not whole-line.
(b) **IMPOSSIBLE** — per-word rotation needs a per-word transform; titles
are baked to one static PNG and the shader's per-word tools are
reveal/brighten/dim/soften/vertical-resample/flash only — a pixel resample
cannot rotate a glyph. Honest fallback, not the effect: whole-line clockwise
spin-in exists as "Flat Spin" (enter `Move::Spin`, `panes/captions.rs`) +
reveal, but that spins the entire phrase as one card and is visibly not
word-by-word clockwise entry.
(c) Touches (for the fallback only): `src/crates/concat-core/src/motion.rs`
(`Move::Spin`); no per-word glyph-transform channel exists anywhere in
`src/crates/concat-core/src/motion.rs`, `src/crates/concat-core/src/shader.rs`,
or `src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`.
Do not fake it with `Move::Spin` + reveal and call it Clockwise.

### 14. Main Subject — IMPOSSIBLE

(a) Visible behaviour — **VERIFY vs browser report:** the phrase's
main-subject word(s) — the key noun/name/outcome — are emphasised against
the rest of the line (different colour and/or larger size and/or a pop),
while the other words stay plain; emphasis is semantic (which word
matters), not tied to the travelling spoken moment; runs for the whole
caption duration.
(b) **IMPOSSIBLE** — two missing pieces, both engine limits: (1) no
per-word accent colour and no per-word scale — the shader can only
brighten (×1.3) / dim (0.45 alpha) words, and `CaptionLook` has no
emphasis-word field (`src/crates/concat-doc/src/model/look.rs`); (2) no
semantic emphasis selection — Cupcat knows word *timings*, not which word
is the subject. If the browser report instead shows Main Subject is just
the spoken word brightening as it is read, reclassify as **DIRECT** via
"Highlight Travel" / "Active Word Brighten" (`highlight: Travel`,
`panes/captions.rs`) — but on the name + spec §2.3 (emphasis words: 1–3 per
sentence, different colour/larger, independent of the moving highlight) it
is the emphasis reading.
(c) Touches (for a fix): a per-word accent-colour/size channel in the reveal
shader (`src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`)
plus an emphasis-word picker in the caption model
(`src/crates/concat-doc/src/model/look.rs`); neither exists.

### 15. Interlace Slide — NEW-PRIMITIVE (`interlace`)

(a) Visible behaviour — **VERIFY vs browser report:** words slide in
interleaved from alternating sides — odd words from one side, even words
from the other (or the two lines of a phrase slide in from opposite sides,
interlacing into place); word-at-a-time arrival, motion = horizontal slide
with direction alternating by word; runs once per word arrival.
(b) **NEW-PRIMITIVE** — new reveal knob `interlace` in the
`concat.caption-reveal` shader: per-word horizontal resample offset whose
direction flips by word-index parity (even words from the left, odd from
the right, or vice versa), decaying over the word's arrival span. Same
resample mechanism as the existing `slide` knob, which is vertical-only and
single-direction; `Move::SlideLeft` / `SlideRight` move the whole baked
picture, not alternating words.
(c) Touches: `src/crates/concat-effects/packages/concat.caption-reveal/effect.toml`
(add `interlace` param) + `effect.wgsl` (offset sign by word-index parity)
+ `src/crates/concat-doc/src/model/look.rs` (`WordFx`/`CaptionLook` field)
+ one library entry in `src/crates/concat/src/panes/captions.rs`.

### 16. Side Insert — NEW-PRIMITIVE (`side`)

(a) Visible behaviour — **VERIFY vs browser report:** each word inserts
from the side — sliding in horizontally (from left or right) as it is
spoken, one word at a time, settling into its place on the line; the rest
of the phrase is already in place or arrives the same way; runs once per
word arrival, for the whole caption duration. No colour/size change implied.
(b) **NEW-PRIMITIVE** — new reveal knob `side` in the
`concat.caption-reveal` shader: per-word *horizontal* slide-in resample
(from left, or from right — one direction per entry), decaying over the
word's arrival span. The existing `slide` knob is vertical-only (~2% frame
height, from below); the existing "Word Slide" library entry pairs
whole-clip `Move::SlideLeft` (entire phrase slides as one card) with that
vertical per-word resample — neither is a per-word horizontal entry.
(c) Touches: `src/crates/concat-effects/packages/concat.caption-reveal/effect.toml`
(add `side` param, or extend `slide` with a direction) + `effect.wgsl`
(horizontal per-word offset) + `src/crates/concat-doc/src/model/look.rs`
(`WordFx`/`CaptionLook` field) + one library entry in
`src/crates/concat/src/panes/captions.rs`.

---

### 17. Flip — NEW-PRIMITIVE (`WordFx::Flip`)

(a) Visible behaviour — **VERIFY vs browser report.** One word at a time, in
speech order: each word flips into place (a fast horizontal squash-through
/ card-flip) as it is spoken, then sits still; the flip runs per word across
the whole caption duration, not once for the line.
(b) **NEW-PRIMITIVE** — new `WordFx::Flip` / reveal knob `flip` in
`concat.caption-reveal`: per arriving word, squash its pixels horizontally
by `cos()` over its spoken span, mirroring `Move::Flip`
(`stretch_x = cos(...)`) but applied per word in the shader, exactly as the
existing `slide` knob does a per-word vertical resample. True 3D rotateX
flip is NOT part of this — Cupcat flip is a 2D squash, same as today.
(c) Touches: `src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`
+ `effect.toml` (new `flip` param), `src/crates/concat-doc/src/model/look.rs`
(`WordFx::Flip`), `src/crates/concat/src/panes/captions.rs` (new library
entry). Existing whole-line fallback already in the library: "Flip Up"
(`Move::Flip` enter, `reveal: false`, Off/None) — whole line only, not
word-by-word, so it is not the DIRECT match.

### 18. Layered Fade — DIRECT

(a) Visible behaviour — **VERIFY vs browser report.** Whole phrase visible
throughout; words fade in one after another in speech order, each fading
over roughly the first half of its spoken span, earlier words staying lit
underneath — a staggered, overlapping fade, i.e. layers of opacity building
left to right. Runs for the whole caption duration.
(b) **DIRECT** — existing library entry "Word Fade" (`panes/captions.rs`):
`enter: Move::Fade`, `reveal: true`, `highlight: WordHighlight::Travel`,
`word_fx: WordFx::Soft` (fade-in over the first half of the word's span).
That is this behaviour as Cupcat already renders it.
(c) Touches nothing new — `src/crates/concat/src/panes/captions.rs`
("Word Fade"); shader knob `soften` in
`src/crates/concat-effects/packages/concat.caption-reveal/effect.toml`.
Caveat: if the browser report shows "layered" means stacked ghost copies /
translucent duplicate layers of the text, the verdict flips to IMPOSSIBLE
(no duplicate-layer channel on a baked title).

### 19. 2 Plus 1 — NEW-PRIMITIVE (`word_group`)

(a) Visible behaviour — **VERIFY vs browser report.** Words reveal in a
repeating 2-then-1 grouping rhythm: two words arrive together, then a
single word, then two, then one — a grouped pulse across the phrase rather
than a strict one-word-at-a-time step. Whole caption duration.
(b) **NEW-PRIMITIVE** — new reveal knob `word_group` (group pattern, e.g.
`2,1` repeating) in `concat.caption-reveal`: quantise `progress` so reveal
keys land on group boundaries instead of every word start (`word_step` is
currently strictly 1/word-count, one key per word). Grouping is a
reveal-order change only, so it fits the existing shader; no new motion
needed.
(c) Touches: `src/crates/concat-effects/packages/concat.caption-reveal/effect.toml`
+ `effect.wgsl` (new `word_group` param), `src/crates/concat-doc/src/model/look.rs`
(grouping field on the look), `src/crates/concat/src/panes/captions.rs`
(new library entry). Alternate reading: if "2 Plus 1" means two muted words
+ one accent-coloured word, the verdict flips to IMPOSSIBLE — no per-word
accent colour exists (shader brightens/dims only).

### 20. Cross Combo — NEW-PRIMITIVE (`WordFx::Cross` / `cross_slide`)

(a) Visible behaviour — **VERIFY vs browser report.** Words arrive from
alternating opposite sides and cross: odd words slide in from the left,
even words from the right (or vice versa), crossing each other's path as
the phrase builds, one word at a time in speech order. Whole caption
duration.
(b) **NEW-PRIMITIVE** — new reveal knob `cross_slide` / `WordFx::Cross`:
per-word horizontal resample in the shader whose direction alternates by
word index (even words from the left, odd from the right), extending the
existing `slide` knob, which is uniform and vertical-only (rise ~2% frame
height). Cupcat's whole-line `Move::SlideLeft` / `SlideRight` can only pick
one direction for the entire line, and `WordFx::Slide` has no direction
alternation.
(c) Touches: `src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`
+ `effect.toml` (new `cross_slide` param), `src/crates/concat-doc/src/model/look.rs`
(`WordFx::Cross`), `src/crates/concat/src/panes/captions.rs` (new entry).
Alternate reading: if the browser report shows "Cross Combo" is just a
two-move whole-line combo (e.g. flip + slide, no alternation), the verdict
drops to DIRECT as a new `CAPTION_ANIMATIONS` tuple of existing moves.

### 21. Graded Swap — IMPOSSIBLE

(a) Visible behaviour — **VERIFY vs browser report.** As the highlight
travels, each word takes the next shade in a graded colour scale — words
swap colour step by step across the phrase (a gradient walked word by
word), possibly with the spoken word swapping position/colour with its
neighbour. Runs for the whole caption duration.
(b) **IMPOSSIBLE** — honest engine limit. The reveal shader can brighten
(×1.3) and dim (0.45) per word; it cannot recolour a word, cannot paint a
gradient across words, and cannot give the active word an accent colour.
A positional swap is equally impossible: the title is one baked PNG, no
per-word transform exists. Closest approximation is `highlight: Travel`
(brighten active, dim rest) — a brightness step, not a graded colour swap —
and it must not be sold as this effect.
(c) Touches (for the approximation only):
`src/crates/concat-effects/packages/concat.caption-reveal/effect.toml`
(`highlight: 1` Travel) and `src/crates/concat/src/panes/captions.rs`
("Highlight Travel"). No file can implement the real effect without a
per-word colour channel the engine does not have.

### 22. Highlight Slide — DIRECT

(a) Visible behaviour — **VERIFY vs browser report.** The whole phrase
stays visible; emphasis slides/travels across it word by word as the audio
plays — the spoken word is the live one, the rest sit muted, stepping at
each word start (karaoke-family behaviour; SPEC §2.2–§2.3). Runs for the
whole caption duration.
(b) **DIRECT** — existing library entry "Highlight Travel"
(`panes/captions.rs`): `enter: Move::SlideLeft`, `reveal: true`,
`highlight: WordHighlight::Travel`, `word_fx: WordFx::Slide` — the
travelling bright word + slide arrival is exactly this. The step is tied to
word starts via `progress` keyed on kept word timings (`Title.word_timings`,
`concat-doc/src/model/look.rs`).
(c) Touches nothing new — `src/crates/concat/src/panes/captions.rs`
("Highlight Travel"); shader knobs `highlight: 1` + `slide` in
`src/crates/concat-effects/packages/concat.caption-reveal/effect.toml`.
Caveat: if the browser report shows a continuous sliding coloured bar/pill
behind the active word (not a brightness step), the verdict flips to
IMPOSSIBLE — the plate is one static rectangle behind the whole title, no
per-word pill background exists.

### 23. Random Paste — NEW-PRIMITIVE (`shuffle`)

(a) Visible behaviour — **VERIFY vs browser report.** Words paste in one by
one in a shuffled, non-speech order — each word appears at a surprising
moment/spot like a sticker pasted on, rather than marching left to right —
across the caption's entrance/first portion.
(b) **NEW-PRIMITIVE** — new reveal knob `shuffle` (seeded permutation) in
`concat.caption-reveal`: as `progress` rises, words reveal in a fixed
pseudo-random order instead of speech order (permute the `RevealMap`
index → word mapping; the map already encodes index/word-count per word,
`concat-core/src/shader.rs`). Scoped as an entrance flourish only: shuffled
order deliberately breaks the word-locked read-along, so it must not drive
the travelling highlight.
(c) Touches: `src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`
+ `effect.toml` (new `shuffle` param), `src/crates/concat-doc/src/model/look.rs`,
`src/crates/concat/src/panes/captions.rs` (new entry). Caveat: if the
browser report shows words landing at random *positions/scales* (not just
random order in place), the verdict flips to IMPOSSIBLE — no per-word
transform on a baked title.

### 24. Combo Paste — NEW-PRIMITIVE (combined `WordFx`)

(a) Visible behaviour — **VERIFY vs browser report.** Words paste in with a
combined arrival — pop + slide + flash together on each word (a "combo" of
the single word-arrival effects), one word at a time in speech order,
across the caption duration.
(b) **NEW-PRIMITIVE** — combined `WordFx`: today `WordFx` is a single enum
(None/Soft/Pop/Slide, `look.rs`) and each library entry carries exactly one
`word_fx`, so flash (`Pop`) and slide (`Slide`) can never co-occur on one
word. Add `WordFx::PopSlide` (or a second `word_fx` slot / bitmask) and
apply both in the shader — `flash` brightness spike plus `slide` vertical
resample on the same arriving word. Existing singles it combines: "Word Pop"
(Travel + Pop) and "Word Slide" (Travel + Slide).
(c) Touches: `src/crates/concat-doc/src/model/look.rs` (`WordFx`
extension), `src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`
(apply `flash` + `slide` together; params already exist in `effect.toml`),
`src/crates/concat/src/panes/captions.rs` (new entry). Alternate reading:
if the browser report shows "Combo Paste" is group-paste (several words
arriving at once, no combined fx), it collapses into the §19 `word_group`
knob instead — same NEW-PRIMITIVE family, different parameter.

---

### 25. Quick Erase — NEW-PRIMITIVE (`erase`)

(a) Visible behaviour — **VERIFY vs browser report:** the caption line is
wiped/erased away quickly, most plausibly word-by-word (or
character-by-character) in reverse reading order, like a fast
backspace/wipe-out; runs once, at the **end** of the caption's life (an
exit, not an entrance); no colour or size change, just a rapid
disappearance. (Whether the erase sweeps left-to-right, right-to-left, or
word-by-word is NOT confirmed — VERIFY.)
(b) **NEW-PRIMITIVE** — new reveal knob `erase` (reverse reveal) in the
`concat.caption-reveal` shader: when the exit starts, `progress` runs
1 → 0 and words hide in reverse spoken order, driven by the existing
`word_step` encoding. Cupcat has no reverse/re-erase today: `progress`
only rises 0 → 1 (reveal), and the only exits are whole-line `Move`s
(Fade / Slide / ZoomOut) in `concat-core/src/motion.rs` — a whole-line
fade is not an erase sweep.
(c) Touches: `src/crates/concat-effects/packages/concat.caption-reveal/effect.toml`
(new `erase` param) +
`src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`
(reverse the `progress`-vs-word-index gate at exit), plus a new library
entry in `src/crates/concat/src/panes/captions.rs` (`CAPTION_ANIMATIONS`,
exit-timed; exit ≈ ⅕ of caption per the proportional-timing rule in
`CAPTION-PRIMITIVES-NOTES.md` §5).

### 26. Bracket Typing — NEW-PRIMITIVE (`char_step`)

(a) Visible behaviour — **VERIFY vs browser report:** the caption types on
one word (or character) at a time, left to right, with square brackets
framing the typing — most plausibly brackets around the active word / the
line as it types; runs for the whole caption duration as words arrive; no
colour change. (Whether it is per-character or per-word, and whether the
brackets sit on the active word only or the whole line, is NOT confirmed —
VERIFY.)
(b) **NEW-PRIMITIVE** — new reveal knob `char_step`: the shader's
`RevealMap` currently encodes **word** index (index / word_count); a
character-level reveal needs the map re-encoded per character so `progress`
steps character-by-character instead of word-by-word. The bracket frame
itself is a second gap: Cupcat's plate is one static rectangle behind the
whole title, so a bracket that tracks the active word needs a per-word
frame channel, not just the char step.
(c) Touches: `src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`
+ `effect.toml` (new `char_step` param) and the `RevealMap` encoding in
`src/crates/concat-core/src/shader.rs`; nearest existing entry is "Word
Typewriter" in `src/crates/concat/src/panes/captions.rs` (reveal + Travel +
Slide) — word-level only, no cursor/brackets (no per-character reveal).

### 27. Feather — DIRECT

(a) Visible behaviour — **VERIFY vs browser report:** each word arrives
with a soft, feathered fade — gentle opacity ramp rather than a hard on/off
switch, no motion, no colour change; runs word-by-word for the whole
caption duration. (Whether "feather" also means a soft / blurred edge on
the glyphs is NOT confirmed — VERIFY; if it does, see (b).)
(b) **DIRECT** — `WordFx::Soft` (`soften` knob) via the existing library
entry **"Word Fade"** (`panes/captions.rs`: reveal + Travel highlight +
Soft word_fx): a word fades in over the first half of its spoken span.
Caveat: if the browser report shows Feather is a **blurred/feathered
glyph edge**, this flips to **IMPOSSIBLE** — there is no blur channel on
`Title`/`TitleStyle`/`Pose`; the DIRECT verdict covers the soft-fade
reading only.
(c) Touches: no new code: existing entry "Word Fade" in
`src/crates/concat/src/panes/captions.rs` (`CAPTION_ANIMATIONS`); knob
`soften` in
`src/crates/concat-effects/packages/concat.caption-reveal/effect.toml` +
`effect.wgsl`.

### 28. Expand — DIRECT

(a) Visible behaviour — **VERIFY vs browser report:** the caption
grows/expands into place — most plausibly the whole line (or each word as
spoken) scaling up from small to resting size, possibly with a slight
overshoot; runs once at the start (entrance), or word-by-word through the
caption. (Whether it is whole-line or per-word, and whether letter-spacing
also widens, is NOT confirmed — VERIFY.)
(b) **DIRECT** — `Move::ZoomIn` via existing entries **"Zoom In"** (whole
line) or **"Word Zoom"** (`panes/captions.rs`: reveal + Travel + Pop
word_fx, i.e. word-by-word arrival with a flash). Caveat: if the browser
report shows Expand is an **animated letter-spacing/tracking widen**, that
part is IMPOSSIBLE — tracking is never animated; the DIRECT verdict covers
the scale-up reading only. Also, a true per-word scale pop is faked (flash,
not glyph scaling) — see effect 30.
(c) Touches: no new code: `Move::ZoomIn` in
`src/crates/concat-core/src/motion.rs`; entries "Zoom In" / "Word Zoom" in
`src/crates/concat/src/panes/captions.rs`.

### 29. Line-by-line Discoloration — IMPOSSIBLE

(a) Visible behaviour — **VERIFY vs browser report:** the caption changes
colour **line by line** as it is spoken — each line flips to a different
(accent) colour when its turn comes, while the other line(s) stay in the
base colour; runs for the whole caption duration, stepped per line rather
than per word. (Whether the change is a true colour flip or just a
brightness/dim change, and whether already-spoken lines stay changed or
revert, is NOT confirmed — VERIFY.)
(b) **IMPOSSIBLE** — no per-word/per-line accent colour exists in Cupcat.
The reveal shader can only **brighten (×1.3) and dim (0.45 alpha)** words
via `highlight` Travel/Fill; it cannot recolour a word or a line. Fill
recolours the whole line only (CapCut firsthand §2 notes the same limit on
CapCut's side). Note: if the browser report shows the effect is
brightness-only (dim/bright per line, no hue change), a **NEW-PRIMITIVE**
`line_step` knob — grouping the `word_step` encoding by line instead of by
word — would become the correct verdict; as a colour change it is
impossible as named.
(c) Touches (the gap): `src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`
(no colour channel; `RevealMap` in `src/crates/concat-core/src/shader.rs`
encodes word index only, no line index) and the style model
(`CaptionLook`/`WordHighlight` Off/Travel/Fill — brighten/dim only).
Nearest existing approximation: "Highlight Travel" in
`src/crates/concat/src/panes/captions.rs` — per-word dim/bright, not
per-line, not a colour change.

### 30. Karaoke Pop — DIRECT

(a) Visible behaviour — **VERIFY vs browser report:** the whole phrase stays
visible and each word **pops** (brief scale-up with overshoot) exactly as
it is spoken, stepping word-by-word for the whole caption duration;
unspoken words sit muted. (Firsthand note, analysis §4: Karaoke Pop was
applied in the CapCut web editor and **no per-word popping could be
clearly distinguished** at the small preview size — so even the
pop-vs-highlight reading is VERIFY vs the browser report.)
(b) **DIRECT** — existing library entry **"Word Pop"**
(`panes/captions.rs`: reveal + Travel highlight + `WordFx::Pop`) and its
Fill sibling **"Karaoke Word Fill"** / **"Sing-Along Fill"**: word-by-word
arrival stepped on kept word timings, travelling (or filling) highlight.
Honest limit, stated not hidden: Cupcat titles are baked to one static PNG
with a single whole-picture `Pose`, so the per-word "pop" renders as a
**fade + brightness flash (up to ×1.35)**, not a true per-glyph scale
overshoot. If the browser report shows CapCut's version genuinely scales
each glyph, the true-scale half of this effect is IMPOSSIBLE in the current
engine and "Word Pop" is an approximation, not a replica.
(c) Touches: no new code: entries "Word Pop", "Karaoke Word Fill",
"Sing-Along Fill" in `src/crates/concat/src/panes/captions.rs`; knobs
`flash` + `highlight` (Travel = 1, Fill = 2) in
`src/crates/concat-effects/packages/concat.caption-reveal/effect.toml` +
`effect.wgsl`; word timings persisted per
`src/crates/concat-doc/src/model/look.rs` (`WordHighlight`, `WordFx`).

### 31. Green Text — IMPOSSIBLE

(a) Visible behaviour — **VERIFY vs browser report:** the caption text
renders / turns **green** — most plausibly the active word (or the whole
line) switches to green as it is spoken, i.e. a colour-change effect, not
a static style; runs word-by-word or for the whole caption duration.
(Whether green applies to the active word only, the whole line, or the line
permanently after speaking, is NOT confirmed — VERIFY.)
(b) **IMPOSSIBLE** — same limit as effect 29: the engine has no per-word
accent colour and no animated recolour. A static green fill **can** be set
on the whole line (style `fillColor`), but that is a style choice, not this
animation — it would make every caption green from the first frame with no
travelling change. A green that travels word-by-word, or flips on at a
word's moment, needs a per-word colour channel the shader does not have.
(c) Touches (the gap): `src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`
(brighten/dim only, no hue) and the style model; the whole-line static
green is settable via the existing fill colour in the caption look
(`panes/captions.rs` / `caption_base`), which is **not** an equivalent of
this effect.

### 32. End Color Change — IMPOSSIBLE

(a) Visible behaviour — **VERIFY vs browser report:** at the **end** of
the caption — most plausibly on the last word, or as the phrase finishes —
the text changes colour (e.g. flips to an accent colour for a final beat
before leaving); runs once, at the end of the caption's life; no motion
implied by the name. (What exactly changes colour — last word, whole line
— and to what, and whether it persists into the exit, is NOT confirmed —
VERIFY.)
(b) **IMPOSSIBLE** — no animated colour change and no end-triggered
recolour exist: there is no colour channel in the reveal shader, no
per-word accent colour, and no end-of-caption colour event in the engine.
The closest existing behaviour, Fill highlight keeping spoken words lit,
is a brightness state, not a colour change; a `Move` exit (Fade/Slide)
changes opacity/position, never hue.
(c) Touches (the gap): `src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`
+ `effect.toml` (no colour param) and the exit path
(`animation_motion_for` in `src/crates/concat/src/panes/captions.rs`,
which keys only whole-line moves). A fix would need a new per-word colour
channel through the baked title — a model change, not a knob tweak — so
this is recorded as IMPOSSIBLE rather than NEW-PRIMITIVE.

---

### 33. Color Change & Zoom — IMPOSSIBLE

(a) Visible behaviour — **VERIFY vs browser report.** Word-by-word effect
(Captions tab family is mostly word-level): as each word is spoken it flips
to an accent colour **and** scales up past resting size, then settles; the
colour change is the defining half, the zoom is the punch. Runs for the
whole caption duration, stepping at word starts. **VERIFY:** whether the
colour flip is per-word or whole-line, and whether the zoom is per-word or
a single whole-line entrance zoom.
(b) **IMPOSSIBLE.** The zoom half exists (`Move::ZoomIn`), but the
colour-change half cannot be built: the reveal shader brightens/dims only —
there is no per-word accent-colour channel, and a whole-line fill recolour
is not a per-word colour change. Closest honest approximation is highlight
Travel + `flash` (brighten ×1.35 on arrival) + `ZoomIn` enter, which reads
as a brightness lift, not a colour change.
(c) Touches: no file to touch — no knob exists. The nearest existing pieces
are `highlight: WordHighlight::Travel` + `word_fx: WordFx::Flash` in
`src/crates/concat-effects/packages/concat.caption-reveal/effect.toml` and
`Move::ZoomIn` in `src/crates/concat-core/src/motion.rs`; a true version
would need a new per-word colour channel in the `RevealMap`/shader
(`src/crates/concat-core/src/shader.rs`), which the engine does not have.

### 34. Word Shrinking — IMPOSSIBLE

(a) Visible behaviour — **VERIFY vs browser report.** Word-by-word: each
word arrives at full size and then shrinks (or arrives large and shrinks to
resting size) as it is spoken, stepping word to word for the whole caption
duration. **VERIFY:** shrink-after-arrival vs shrink-on-arrival, and
whether the already-spoken words stay shrunk or return to full size.
(b) **IMPOSSIBLE.** Per-word scale as an object is impossible — the title
is one baked PNG, motion is one `Pose` for the whole picture ("Active Word
Emphasis brightens and flashes; it does not enlarge the word" — shrinking
is the same missing channel in reverse). Whole-clip `Move::ZoomOut`
shrinks the entire line at once, which is not a per-word shrink.
(c) Touches: no file to touch. Nearest existing pieces are `Move::ZoomOut`
(whole-clip) in `src/crates/concat-core/src/motion.rs` and
`word_fx: WordFx::Soft` (per-word fade only) in
`src/crates/concat-effects/packages/concat.caption-reveal/effect.toml`;
neither scales one word.

### 35. Twist — IMPOSSIBLE

(a) Visible behaviour — **VERIFY vs browser report.** Word-by-word: each
word twists (rotates / skews around its centre, possibly with a 3D-ish
turn) as it arrives, stepping at word starts for the whole caption
duration. **VERIFY:** per-word vs whole-line, and whether the twist is a
flat 2D rotation or a perspective/3D turn.
(b) **IMPOSSIBLE.** Two stacked limits: (i) per-word rotation needs a
per-word transform, which the baked-PNG + single-`Pose` model cannot do;
(ii) if the twist is a true 3D/perspective turn, true 3D does not exist in
the engine (Flip is a 2D `cos()` squash). Whole-clip `Move::Spin` (flat
full turn) or `Move::Swing` (sign-on-a-hook swing) are whole-line only and
are not a per-word twist.
(c) Touches: no file to touch. Nearest existing pieces are `Move::Spin` /
`Move::Swing` / `Move::Flip` in `src/crates/concat-core/src/motion.rs`; all
act on the whole title, none per word.

### 36. Multiline Combo II — NEW-PRIMITIVE (`line_step`)

(a) Visible behaviour — **VERIFY vs browser report.** Multi-line combo: the
caption's two lines arrive in sequence as a combined entrance — e.g. line 1
pops/slides in, then line 2 follows with a different move, so the phrase
builds line by line rather than all at once. Whole-line scope (the "combo"
is across lines, not within a word). Runs once at the caption's entrance.
**VERIFY:** the exact per-line moves, the delay between lines, and what
distinguishes "II" from the sibling combo effects (e.g. "Cross Combo",
"Combo Paste").
(b) **NEW-PRIMITIVE.** Name: reveal knob `line_step` (a `progress`-gate in
the caption-reveal shader). How it works: the shader already steps per word
via `word_step`; `line_step` groups words by their rendered line and holds
`progress` at each line boundary for a short beat, so line 2 only begins
revealing after line 1 is fully in — the existing whole-clip enter
(`Move::Pop`/`SlideUp`) then reads as a two-stage combo. No per-word
transform is needed because the staging is a reveal-timing gate, not a
motion of individual words.
(c) Touches: `src/crates/concat-effects/packages/concat.caption-reveal/effect.toml`
(new `line_step` param) + `effect.wgsl` in the same package (gate
`progress` at line boundaries; `RevealMap` in
`src/crates/concat-core/src/shader.rs` must carry a per-word line index) +
a library tuple in `src/crates/concat/src/panes/captions.rs`
(`CAPTION_ANIMATIONS`).

### 37. Border pop-up Ⅱ — IMPOSSIBLE

(a) Visible behaviour — **VERIFY vs browser report.** A border/outline pops
up around the text — most likely per word as spoken (Captions-tab family is
mostly word-level), each word gaining a visible border with a small pop as
it arrives, for the whole caption duration. **VERIFY:** per-word vs
whole-line border; border = stroke around glyphs vs a rectangular frame
around the word; and what differs from "Border pop-up Ⅲ" (weight, speed,
order, or frame vs stroke).
(b) **IMPOSSIBLE.** A per-word border needs a per-word outline/frame
channel, which does not exist: the stroke (`stroke_color/width`) and plate
in `TitleStyle` are single static values for the whole title
(`src/crates/concat-doc/src/model/look.rs`), the plate is one static
rectangle behind the whole title, and the reveal shader can only
brighten/dim per-word pixels, not draw an outline around one word.
**Conditional:** if the browser report shows the border is whole-line (one
frame around the full caption popping in at entrance), the verdict flips to
NEW-PRIMITIVE — an animated `stroke_pop` knob ramping whole-title
`stroke_width` 0 → set over the enter.
(c) Touches: no file to touch for the per-word reading. Nearest existing
pieces are the static `stroke_color` / `stroke_width` and `plate` fields in
`src/crates/concat-doc/src/model/look.rs`; there is no animated or per-word
stroke anywhere.

### 38. Border pop-up Ⅲ — IMPOSSIBLE

(a) Visible behaviour — **VERIFY vs browser report.** Same family as Ⅱ: a
border pops up around the text, presumably per word as spoken, for the whole
caption duration — a variant of Ⅱ, most likely differing in border weight,
pop timing, or pop order (e.g. thicker frame, faster pop, or border
arriving before vs after the word). **VERIFY:** per-word vs whole-line, and
the exact difference from Ⅱ.
(b) **IMPOSSIBLE.** Same reason as Ⅱ: no per-word outline/frame channel;
static whole-title stroke/plate only; the shader cannot draw a border
around one word. Same conditional flip: if the browser report shows a
whole-line frame, this becomes NEW-PRIMITIVE (animated `stroke_pop` knob,
same as Ⅱ, with a different width/timing preset) rather than impossible.
(c) Touches: no file to touch for the per-word reading. Same nearest pieces
as Ⅱ: `stroke_color` / `stroke_width` / `plate` in
`src/crates/concat-doc/src/model/look.rs`; no animated or per-word stroke
exists.

### 39. Background Fade — NEW-PRIMITIVE (`plate_opacity`)

(a) Visible behaviour — **VERIFY vs browser report.** The background plate
behind the text fades in (and/or out) while the text itself stays fully
visible — i.e. the box/pill behind the caption eases from transparent to
its colour, most likely once over the caption's entrance (or slowly across
its duration). Whole-line scope. **VERIFY:** fade-in only vs
fade-in-and-out, and whether the fade spans the entrance or the whole
caption duration.
(b) **NEW-PRIMITIVE.** Name: animated `plate_opacity` knob. How it works:
`TitleStyle.plate` already exists as a static colour; a new 0–1
`plate_opacity` parameter, keyed over the enter (or the caption duration),
fades only the plate's alpha while the glyph pixels are untouched — the
plate and the text are already separate layers in the render (plate pixels
are `1.0` in the `RevealMap`, never displaced or re-tinted by the reveal
shader), so fading the plate alone is a new opacity channel on an existing
layer, not a new render path.
(c) Touches: `src/crates/concat-doc/src/model/look.rs` (`TitleStyle.plate`
— add `plate_opacity` + keying) and the plate's render path (wherever
`plate` is painted; the reveal shader package
`src/crates/concat-effects/packages/concat.caption-reveal/` must leave
plate pixels out of the fade, as it already does for `slide`). No new
`Move`/`Cycle` needed.

### 40. Slight Stretch — DIRECT

(a) Visible behaviour — **VERIFY vs browser report.** The whole line
stretches slightly — a subtle horizontal squash-and-recover (a gentle
wide-then-settle), low amplitude, most likely once at entrance or as a soft
loop for the whole caption duration. Whole-line scope; the word "slight" is
the point — a few percent, not a cartoon squash. **VERIFY:** entrance-once
vs continuous loop, and horizontal vs vertical stretch.
(b) **DIRECT.** Existing primitive `Move::Squash` — "squashed flat and
wide, springing back to shape" (`src/crates/concat-core/src/motion.rs`) —
is exactly a stretch-and-recover, and the library already ships it as
"Liquid Stretch" (`Squash` enter + `Squash` exit + `Float` loop,
`src/crates/concat/src/panes/captions.rs`). The "slight" part is a
magnitude/duration setting: keep the enter short (proportional timing
already clamps enters to 0.15–0.5 s) and the squash shallow.
(c) Touches: no new code; use the existing "Liquid Stretch" entry in
`src/crates/concat/src/panes/captions.rs` (`CAPTION_ANIMATIONS`), driven by
`Move::Squash` in `src/crates/concat-core/src/motion.rs`. If the browser
report shows it is a continuous subtle loop rather than an entrance, the
same entry's `Float` loop (or `Cycle::Breathe`) already covers the loop
half — still no new primitive.

### 41. Spin and bounce — DIRECT

(a) Visible behaviour — **VERIFY vs browser report.** The line spins (a full
turn) and then bounces (lands with hops / a springy settle) — most likely a
whole-line entrance: spin in, bounce to rest. Whole-line scope. Runs once
at entrance. **VERIFY:** whole-line vs per-word, and the order
(spin-then-bounce vs bounce-while-spinning).
(b) **DIRECT.** Both halves are existing whole-clip primitives: `Move::Spin`
("turns a whole turn clockwise as it grows or shrinks") and `Move::Bounce`
("scale grows by hops, landing on its size") in
`src/crates/concat-core/src/motion.rs`. A library entry combining them
needs only a new tuple in `CAPTION_ANIMATIONS` (e.g. `Spin` enter +
`Bounce` exit/loop shape) — a new entry, not a new primitive.
**Conditional:** if the browser report shows the spin-and-bounce is
per-word, the verdict flips to IMPOSSIBLE (per-word transform, baked-PNG
limit).
(c) Touches: `src/crates/concat/src/panes/captions.rs`
(`CAPTION_ANIMATIONS` — new tuple from existing `MoveKind::Spin` +
`MoveKind::Bounce`); the primitives themselves live in
`src/crates/concat-core/src/motion.rs`. Nearest existing entries: "Spin In"
and "Bounce In" in the same library file.

### 42. Zoom in & Color up — DIRECT

(a) Visible behaviour — **VERIFY vs browser report.** The text zooms in
while its colour "lifts" — brightens / becomes more vivid — as it arrives,
most likely per word as spoken (Captions-tab family), for the whole caption
duration. **VERIFY:** whether "color up" is a brightness/vividness lift or
a hue change to a different colour, and whether it is per-word or
whole-line. The verdict below assumes a brightness lift; a hue change flips
it to IMPOSSIBLE (same reason as §33).
(b) **DIRECT.** Zoom: existing `Move::ZoomIn` ("grows: from small into
place, and on past it"). Colour lift: existing reveal knobs —
`highlight: WordHighlight::Travel` (active word brightened ×1.3, others
dimmed) + `word_fx: WordFx::Flash` (brightness flash up to ×1.35 on
arrival), both in
`src/crates/concat-effects/packages/concat.caption-reveal/effect.toml`.
Together they are literally a zoom-in plus a per-word brightness lift; only
a new library tuple combining them is needed, no new primitive.
(c) Touches: `src/crates/concat/src/panes/captions.rs`
(`CAPTION_ANIMATIONS` — new tuple: `ZoomIn` enter + `reveal: true` +
`highlight: Travel` + `word_fx: Flash`); primitives in
`src/crates/concat-core/src/motion.rs` (`Move::ZoomIn`) and
`src/crates/concat-effects/packages/concat.caption-reveal/effect.toml`
(`highlight`, `flash`). Nearest existing entry: "Word Zoom"
(`ZoomIn`/`ZoomOut`) in the same library file.

---

## 44. Flip register — what the browser report must settle

Every line marked **VERIFY vs browser report** is provisional. The verdicts
most likely to flip when the report lands:

| Effect | If the browser report shows… | Verdict becomes |
|---|---|---|
| 6 Waveform Sweep | smooth band independent of word boundaries | NEW-PRIMITIVE (`sweep` position knob) |
| 7 Yellow Shell | shell itself animates / wraps each word | NEW-PRIMITIVE (animated/per-word plate) |
| 8 Red Stack | offset red duplicate layers (extruded stack) | IMPOSSIBLE |
| 10 Beats | pulse locked to music tempo, not word starts | NEW-PRIMITIVE (beat-clock input) |
| 11 Big Firm | words stay larger than neighbours after landing | IMPOSSIBLE (that half) |
| 13→14 Main Subject | just the spoken word brightening | DIRECT ("Highlight Travel") |
| 18 Layered Fade | stacked ghost/duplicate layers | IMPOSSIBLE |
| 19 2 Plus 1 | two muted words + one accent-coloured word | IMPOSSIBLE |
| 20 Cross Combo | just a two-move whole-line combo | DIRECT (tuple of existing moves) |
| 22 Highlight Slide | continuous sliding coloured bar/pill behind active word | IMPOSSIBLE |
| 23 Random Paste | words land at random positions/scales | IMPOSSIBLE |
| 24 Combo Paste | group-paste (several words at once, no combined fx) | NEW-PRIMITIVE (`word_group`) instead |
| 27 Feather | blurred/feathered glyph edge | IMPOSSIBLE |
| 28 Expand | animated letter-spacing/tracking widen | IMPOSSIBLE (that half) |
| 29 Line-by-line Discoloration | brightness-only per line, no hue change | NEW-PRIMITIVE (`line_step`) |
| 30 Karaoke Pop | CapCut genuinely scales each glyph | IMPOSSIBLE (true-scale half; "Word Pop" stays an approximation) |
| 37/38 Border pop-up Ⅱ/Ⅲ | whole-line frame | NEW-PRIMITIVE (`stroke_pop`) |
| 41 Spin and bounce | per-word spin-and-bounce | IMPOSSIBLE |
| 42 Zoom in & Color up | "color up" is a hue change | IMPOSSIBLE |

## 45. Slice sources

- Slice 1 (effects 1–8): `captions-tab-slices/slice-1.md` — DIRECT 2 / NEW-PRIMITIVE 2 / IMPOSSIBLE 4
- Slice 2 (effects 9–16): `captions-tab-slices/slice-2.md` — DIRECT 2 / NEW-PRIMITIVE 4 / IMPOSSIBLE 2
- Slice 3 (effects 17–24): `captions-tab-slices/slice-3.md` — DIRECT 2 / NEW-PRIMITIVE 5 / IMPOSSIBLE 1
- Slice 4 (effects 25–32): `captions-tab-slices/slice-4.md` — DIRECT 3 / NEW-PRIMITIVE 2 / IMPOSSIBLE 3
- Slice 5 (effects 33–42): `captions-tab-slices/slice-5.md` — DIRECT 3 / NEW-PRIMITIVE 2 / IMPOSSIBLE 5

No stream is still waiting — all 5 slices are merged above, all 42 effects accounted for.

---

## 46. Part 3 reconciliation (2026-11-30) — browser report landed

Source: `CAPCUT-FIRSTHAND-ANALYSIS.md` Part 3 (second-pass deep
observation, signed-in session). The report LANDED; the **VERIFY vs
browser report** flags above are now settled where stated. Corrected
inventory: the Captions tab is **66 effects + None tile** (exact grid
count 67 incl. None; the report's "~69" was approximate), not 42.
The 24 new names and their quick verdicts are in §46.3 below.

### 46.1 Flip-register outcomes — what the observation settled

| Effect | Observation | Verdict now |
|---|---|---|
| 2 Iridescence | single word at a time, others hidden, cycling irregularly (no rainbow sheen visible in stills) | IMPOSSIBLE (rainbow sheen) — single-word cycling maps approx. to reveal + Travel |
| 4 Flip Discoloration | word-by-word (only "Watch" visible at 1.07 s) | IMPOSSIBLE as named (colour); flip half → NEW-PRIMITIVE `WordFx::Flip` |
| 6 Waveform Sweep | no smooth band independent of word boundaries observed | DIRECT (unchanged) |
| 7 Yellow Shell | shell itself did not animate | DIRECT (unchanged) |
| 8 Red Stack | no extruded/duplicate layers observed | NEW-PRIMITIVE `stack` (unchanged) |
| 10 Beats | no music-tempo locking observed | DIRECT (unchanged) |
| 11 Big Firm | no evidence words stay larger after landing | DIRECT (unchanged) |
| 18 Layered Fade | no stacked ghost layers observed | DIRECT (unchanged) |
| 19 2 Plus 1 | no colour reading observed | NEW-PRIMITIVE `word_group` (unchanged) |
| 20 Cross Combo | unobserved | NEW-PRIMITIVE (unchanged) |
| 22 Highlight Slide | no coloured pill/bar observed | DIRECT (unchanged) |
| 23 Random Paste | no random positions/scales observed | NEW-PRIMITIVE `shuffle` (unchanged) |
| 24 Combo Paste | no group-paste observed | NEW-PRIMITIVE (unchanged) |
| 26 Bracket Typing | word-by-word typing, current word in `[ word ]` | Typing motion → DIRECT (word reveal + Travel); bracket frame → IMPOSSIBLE. `char_step` NOT needed for the observed word-level behaviour. |
| 27 Feather | no blurred glyph edge observed | DIRECT (unchanged) |
| 28 Expand | no tracking widen observed | DIRECT (unchanged) |
| 29 Line-by-line Discoloration | LINE-by-line, active line YELLOW | IMPOSSIBLE as named (colour); brightness-only per-line → NEW-PRIMITIVE `line_step` stand-in |
| 30 Karaoke Pop | word-by-word, active word GREEN + pop | DIRECT (flash stand-in; colour IMPOSSIBLE, true per-glyph scale still unverified) |
| 32 End Color Change | final word YELLOW, rest white | IMPOSSIBLE (colour); stand-in Fill highlight |
| 33 Color Change & Zoom | WHOLE-LINE yellow + zoom at once (scope corrected) | IMPOSSIBLE (colour); zoom+brighten → DIRECT (ZoomIn + Travel) |
| 34 Word Shrinking | only active word shown (green); word shrinks as used up | Shrink half IMPOSSIBLE (NP-8); single-active-word reveal → DIRECT via reveal + Travel |
| 37/38 Border pop-up Ⅱ/Ⅲ | unobserved | IMPOSSIBLE (unchanged) |
| 41 Spin and bounce | whole-line motion observed | DIRECT (unchanged) |
| 42 Zoom in & Color up | word-by-word, active word green + LARGER | DIRECT (ZoomIn + Travel + flash stand-in; colour IMPOSSIBLE) |
| 1 Rotational Color Cast | never clearly observed | IMPOSSIBLE (unchanged) |
| 5, 9, 12, 13, 14, 15, 16, 17, 21, 25, 31, 35, 36, 39, 40 | unobserved in Part 3 | verdicts unchanged |

Revised 42-effect totals after §46.1: **DIRECT 13** (was 12 — #26
flips NP→DIRECT), **NEW-PRIMITIVE 14** (was 15), **IMPOSSIBLE 15**
(unchanged count; #29 and #33/#42 keep IMPOSSIBLE-as-named with a
NEW-PRIMITIVE/DIRECT stand-in each).

### 46.2 Duration controls + combination rule (new CapCut facts)

- **Duration controls EXIST** (first pass wrongly said none): "In and
  out motion duration" default 0.5 s + "Loop duration" default 0.5 s,
  in the Animation popup's shared bottom row across all four sub-tabs.
  **Set-after-tile rule:** setting a duration BEFORE clicking a tile
  is reset by the tile click; setting it AFTER sticks.
- Captions-tab effects run the whole caption length with no duration
  control of their own.
- **Combination rule:** In + Loop + Captions store one pick per
  sub-tab, but at the caption START the In effect dominates — the
  Captions colour change did not show at the start when combined.
- Auto captions: Generate ran 3 times, ZERO captions (10–14% then
  idle, no error; account showed ✦ 0 credits; reason UNCONFIRMED).
  **Update 17:34 — user says the video had NO voice; cause now
  UNDECIDED pending a third browser pass (audio check + Generate
  retry on a clip with speech). Do not finalize any verdict
  depending on this cause.**
  **Part 4 (hold LIFTED): voice CONFIRMED by listening (woman's
  voiceover + man's voice); Generate retried on a verified-speech
  clip — FOURTH zero result, no error. Reason still UNCONFIRMED
  (✦ 0 credits; silent gating or ASR failure are hypotheses only).
  Cupcat's whisper path is unaffected.**

### 46.4 Part 4 reconciliation (2026-11-30) — third browser report, hold LIFTED

Source: `CAPCUT-FIRSTHAND-ANALYSIS.md` Part 4 — all 67 Captions
entries tested one by one on the 10-word caption "Watch this pop
and see how the words come alive" (9 s, ~0.9 s/word). Counts
corrected: **66 effects + None = 67** (not ~69). Per-effect changes
vs §46.1 (only rows Part 4 moves or resolves are listed; the rest
stand as in §46.1):

| Effect | Part 4 observation | Verdict now |
|---|---|---|
| 22 Highlight Slide | dark/black bar slides left→right, words under it white-on-black | NOT Travel — bar-slide; Cupcat has no per-word bar. Travel+Slide preset is a stand-in only; wipe-based library entry would be closer (open item) |
| 35 Twist | WHOLE-LINE twist (text at an angle, full sentence visible) | flips IMPOSSIBLE → whole-line stand-in (Spin/Swing family) |
| 33 Color Change & Zoom | PROGRESSIVE word-by-word (in-progress words yellow+zoom, earlier white/normal) | scope corrected; ZoomIn+Travel preset already expresses this |
| 26 Bracket Typing | brackets hold words 5–8, typed letter by letter ("[ see how the wo ]") | typing motion DIRECT (word-level); bracket frame IMPOSSIBLE (unchanged) |
| 32 End Color Change | end word yellow; "end" = last word of caption vs line NOT resolved | IMPOSSIBLE (colour); Fill stand-in (unchanged) |
| 1 Rotational Color Cast | whole line, plain white — NO distinct colour change visible | IMPOSSIBLE as named; observed behaviour is effectively plain text |
| 29 Line-by-line Discoloration | each LINE yellow as spoken (line 1 yellow, line 2 white at ~71%) | confirms §46.1: IMPOSSIBLE (colour); line_step stand-in unbuilt |
| 2 Iridescence | one word at a time, rainbow shimmer, gaps with nothing shown, irregular order | IMPOSSIBLE (sheen); single-word cycling ≈ reveal+Travel (unchanged) |
| 4 Flip Discoloration | each word flips + colour, SLOW (12% only "Watch") | IMPOSSIBLE (colour); flip half needs unbuilt WordFx::Flip |
| 7 Yellow Shell | whole line; ACTIVE word in a YELLOW shell/background | IMPOSSIBLE (per-word shell); whole-line yellow plate + Travel is a stand-in |
| 30 Karaoke Pop | cumulative, pops, active GREEN | DIRECT (Fill+Pop stand-in; colour IMPOSSIBLE) — confirmed |
| 34 Word Shrinking | cumulative, active GREEN + SHRINKS | shrink IMPOSSIBLE (NP-8); reveal+Travel stand-in — confirmed |
| 42 Zoom in & Color up | active word zooms + bright GREEN | DIRECT (ZoomIn+Travel+flash; colour IMPOSSIBLE) — confirmed |
| 15 Interlace Slide / 20 Cross Combo | alternating sides / crossing + current word YELLOW | alternating-slide knob + Travel — confirmed (entries exist) |
| 23 Random Paste / 24 Combo Paste | random order + YELLOW / paste + YELLOW | shuffle / combined WordFx unbuilt — stay NOT YET |
| 9 Text Cluster | clusters, current word GREEN | scatter unbuilt; word_group as honest approximation is B3's call |
| 39 Background Fade | background fades in, PURPLE/MAGENTA box | plate_opacity unbuilt — stays NOT YET |
| 36 Multiline Combo I/II | combo per line / ALL CAPS multiline | line_step unbuilt — stays NOT YET |
| 37/38 Border pop-up Ⅱ/Ⅲ, Border Pops Up | ALL CAPS + border; active word TEAL/CYAN (Ⅱ, Pops Up — looked the same) / PURPLE/MAGENTA (Ⅲ) background | IMPOSSIBLE (per-word background) — confirmed |
| 17 Flip / 16 Side Insert | each word flips / inserted from the side | WordFx::Flip / `side` knob unbuilt — stay NOT YET |
| 5 Messy Stack / 13 Clockwise / 14 Main Subject / 21 Graded Swap | pile + angles / per-word rotation / semantic emphasis / position swap | IMPOSSIBLE — confirmed |

**Combination — merge-apply DROPPED.** Part 4 re-tested In (Type 1)
+ Loop (Neon Flicker) + Captions (End Color Change) across the FULL
caption: they do NOT visibly combine (plain white at ~23% and at the
end; no neon, last word white not yellow). The In effect dominates
and Loop + Captions are suppressed even after the entrance finishes.
**Port consequence: the 4-slot merge-apply design is DROPPED.**
Cupcat keeps one animation per caption (existing model) with the
four tabs as four browsers to pick one effect from. Stream D2
removes the merge machinery; duration controls and the four browse
tabs stay.

### 46.3 New Captions names from the Part 3 grid (24, not in the 42)

| Name | Verdict | Cupcat honest form |
|---|---|---|
| Zoom Out | DIRECT | `Move::ZoomOut` + reveal |
| Spring | DIRECT | `Move::Elastic` enter (Cupcat's spring) |
| Bounce Out | DIRECT | `Move::Bounce` exit |
| Shine II | DIRECT | `Cycle::Shimmer` stand-in (shine/glow skin dropped) |
| Ripple II | NEW-PRIMITIVE | `wave`/`ripple` knob, same as Ripple |
| Border Pops Up | IMPOSSIBLE | per-word frame; whole-line reading would be `stroke_pop` NP (unobserved) |
| Typing | DIRECT | word reveal + Travel (same as "Word Typewriter") |
| Verbatim Color | IMPOSSIBLE | colour IS the effect; stand-in Travel |
| Highlighting | DIRECT | "Highlight Travel" |
| Teleportation | DIRECT | Pop + reveal stand-in, honest name "Word Jump" |
| Underscore | IMPOSSIBLE | no underline animation channel; stand-in "Steady Reveal" |
| Multi Fonts | IMPOSSIBLE | font swap is baked at paint time; no stand-in under that name |
| Shimmer | DIRECT | `Cycle::Shimmer` |
| Glitch Shift | DIRECT | Jitter |
| Word Zoom | DIRECT | ZoomIn + Travel + Pop (exists as "Word Zoom") |
| Flashback | DIRECT | Fade + Flash stand-in, honest name "Flash Back" |
| Verbatim Color II | IMPOSSIBLE | same as Verbatim Color |
| Caption Scroll | DIRECT | SlideUp whole-line / reveal |
| Color Overlay | IMPOSSIBLE | colour overlay; stand-in Travel brighten |
| Word Amplification II | DIRECT | ZoomIn + Travel + Pop, honest name "Word Amplify" |
| Shake left and right | DIRECT | Jitter/Sway, honest name "Side Shake" |
| Phrase Zoom in | DIRECT | `Move::ZoomIn` whole-line |
| Copybook | PRESET, not an animation | handwriting-style preset, not a library entry |
| Multiline Combo | NEW-PRIMITIVE | `line_step`, same as Multiline Combo II |

New-name totals: DIRECT 14 · NEW-PRIMITIVE 2 · IMPOSSIBLE 6 ·
preset 1. Combined Captions inventory (42 + 24): **DIRECT 27 ·
NEW-PRIMITIVE 16 · IMPOSSIBLE 21 · preset 1 = 65**, plus the 3
style presets from the plan (Green Text, Yellow Shell, Red Stack)
counted in the plan's Captions DIRECT — reconciled grand total
66 effects + None.
