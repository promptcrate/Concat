# Caption Primitives — what Stream C added (2026-11-29)

Branch `cupcat-rename-anim`, on top of the caption-pipeline audit
(`CAPTION-PIPELINE-AUDIT.md`) and the CapCut behaviour spec
(`CAPCUT-CAPTION-SPEC.md`). This file records what is real now, what
each new primitive actually does, and what is still impossible. It
does not repeat the audit; it says what changed since it.

## 1. Word timings are persisted now

- `Title.word_timings: Vec<WordTime>` (`concat-doc/src/model/look.rs`)
  — one `{start, end}` in seconds from the caption's own start, per
  word of the title's text. Written to the project file
  (`concat-doc/src/file/form.rs`: `part!(WordTime …)` + `Title`
  `over!(… word_timings)`); a file from before this field existed
  loads with empty timings, and its reveal keys evenly, exactly as
  before.
- `Ed::place_captions` stores the cue's timings on the title
  (`timed_words`, same one-per-word guard as before).
- `Ed::set_caption_look` keeps each caption's timings through a
  restyle and **re-keys `progress` from them** — timed, not even.
  The old silent downgrade (whisper-synced reveal → even split on
  any library pick or restyle) is gone. Regression test:
  `a_restyle_keeps_the_timed_keys_and_lands_the_word_knobs`
  (`concat-doc/tests/commands.rs`); round-trip test:
  `a_caption_s_word_timings_and_read_along_look_survive_a_save`
  (`concat-doc/tests/file.rs`).
- `CaptionLook` gains `highlight: WordHighlight` (Off / Travel /
  Fill) and `word_fx: WordFx` (None / Soft / Pop / Slide), also
  persisted (`"highlight":"travel"`, `"word_fx":"pop"` in the file).
  The API wire struct does not expose them yet — a look from the API
  starts Off/None; the desktop sets them.

## 2. Active-word highlight — real, in the render path

Mechanism: the `concat.caption-reveal` shader, not a static bake.

- `RevealMap` re-encoded (`concat-core/src/shader.rs`): a word's
  pixels now hold `index / word_count` (0 first, `(n-1)/n` last —
  the same shares the reveal keys step by), and pixels with no word
  hold **1.0**. The old encoding (last word 1.0, background 0) made a
  word's pixels indistinguishable from the plate and empty canvas
  behind them, so no per-word tint or dim was possible without
  tinting the whole plate. Background is now unmistakable, and a word
  appears exactly when `progress` reaches its start key (previously
  it appeared slightly late, at `i/(n-1)` against keys of `i/n`).
- New shader knobs (`concat.caption-reveal/effect.toml` +
  `effect.wgsl`; all default to the old behaviour, so effects saved
  before this change render exactly as before):
  `word_step` (1 / word count), `highlight` (0 off / 1 travel /
  2 fill), `soften`, `slide`, `flash`. `progress` is unchanged.
- How the active word is found: the shader derives it from
  `progress` and `word_step` — the latest word whose arrival
  `progress` has reached, clamped to the last word. No new key
  tracks were needed, because `progress` is already keyed at the
  word starts (timed where timings are kept, evenly otherwise).
- Travel (1): the spoken word is brightened (×1.3 in linear light)
  and every already-spoken word dims to 0.45 alpha, so one word is
  live at a time. Fill (2): spoken words stay lit and only the
  spoken word brightens — the karaoke fill that grows across the
  phrase.
- Honest limit: the brighten is mostly visible on non-white text.
  White captions — the dominant look — are already at 1.0, so for
  them the emphasis comes almost entirely from the *dimming* of the
  other words. The read-along contrast is real either way, but it is
  a dimming effect with a brighten on top, not a colour flip: there
  is still no per-word accent colour (see §6).

## 3. Per-word arrival effects — real, in the same shader

Because a title is one baked picture, a word cannot be moved or
scaled as an object. What the shader can do per word, driven by the
same `progress`, is what shipped:

- `soften` (WordFx::Soft): a word fades in over the first half of
  its spoken span instead of switching on whole.
- `flash` (WordFx::Pop): a word fades in with a brief brightness
  flash on arrival (up to ×1.35, decaying over its span).
- `slide` (WordFx::Slide): a word still arriving samples from just
  below its place, so it rises ~2% of the frame height as it
  settles. This is a per-pixel resample, not a glyph move: at the
  word's edges a few pixels smear for a few frames while it slides.
  It never moves the plate or the background (those pixels are 1.0
  in the map and are never displaced).
- Typewriter is word-level, not character-level: "Word Typewriter"
  reveals word by word with the travelling highlight and a slide.
  There is no per-character reveal and no cursor glyph.

## 4. New whole-clip primitives (engine)

`concat-core/src/motion.rs` — 17 moves (was 14), 11 loops (was 9).
Each is a distinct motion shape, not a re-combo:

- `Move::Bounce` ("bounce") — scale grows by hops (`bounce_out`),
  landing on its size; exit bounces back down.
- `Move::Elastic` ("elastic") — scale rings past resting size
  several times (`elastic_out`); distinct from Pop's single
  overshoot.
- `Move::Stomp` ("stomp") — falls from above with a bounce and
  lands squashed flat-and-wide, like a stamp; distinct from Drop,
  which has no squash.
- `Cycle::Drift` ("drift") — level side-to-side drift, no turn
  (Sway turns; Float rises).
- `Cycle::Shimmer` ("shimmer") — quick, shallow brightness ripples
  (≤12% opacity), distinct from Breathe's slow deep fade.
- They flow through the existing name parsing (`flatten.rs`), so
  preset TOML files and the motion pickers (which list `Move::ALL` /
  `Cycle::ALL`) pick them up with no further wiring.

## 5. Proportional timing

`animation_motion(entry)` (fixed 0.5 s in / 0.5 s out / 1.0 s lap)
is replaced for real picks by
`animation_motion_for(entry, clip_len_secs, words)`
(`panes/captions.rs`), used by `apply_caption_animation` with each
lane's median caption length and word count
(`caption_lane_typical`):

- enter ≈ a third of the caption, clamped 0.15–0.5 s (revealing
  entries also grow with word count, up to the 0.5 s cap);
- exit ≈ a fifth, clamped 0.1–0.25 s (exits are quick by design —
  a slow exit makes the next phrase feel late);
- enter + exit together never take more than 70% of the caption;
- a loop's lap is the caption's own length, clamped 0.3–2.0 s, so a
  sub-second caption still completes a whole lap and a long one does
  not crawl.
- `animation_motion(entry)` is kept as a wrapper (2.0 s, 3 words)
  for callers with no caption in hand.

## 6. Library: 110 → 116 entries, honest names

`CAPTION_ANIMATIONS` (`panes/captions.rs`) is now 116 entries, all
with distinct (enter, exit, repeat, reveal, highlight, word_fx)
tuples and distinct names (checked mechanically). Every entry with
`reveal=true` (28) now carries a highlight mode; entries that do
not reveal carry Off/None.

New entries: "Bouncy Words", "Elastic Words", "Stomp Words"
(Word by Word, on the new moves, Travel highlight), "Slow Drift"
(Flow, Drift loop), "Shimmer Fade" (Fade, Shimmer loop),
"Sing-Along Fill" (Karaoke & Highlight, Fill highlight).

Renames — the name now says what actually renders:

- Glow family → Bright family: "Neon Glow" → "Bright Fade",
  "Glow Pop" → "Bright Pop", "Neon Rise" → "Bright Rise",
  "Glow Flicker" → "Flicker Fade", "Soft Glow" → "Soft Bright",
  "Glow Spin" → "Bright Spin". There is still no glow.
- Premium family → Showcase (label only, no paywall — unchanged).
- "3D & Flip" family → "Flip & Turn": "3D Flip Up" → "Flip Up",
  "3D Spin" → "Flat Spin", "Perspective Tilt" → "Card Tilt",
  "Cube Rotate" → "Double Spin", "Origami Unfold" → "Unfold",
  "Card Fold In" → "Card Fold". Flip is still a 2D `cos()` squash.
- Karaoke & Highlight: "Active Pill Box" → "Active Word
  Brighten" (no pill exists), "Highlighter Sweep" → "Highlight
  Travel", "Color Flip Pop" → "Active Word Flash",
  "Underline Draw" → "Steady Reveal" (no underline animation),
  "Word Spotlight" → "Active Word Shine", "Scale Active Word" →
  "Active Word Emphasis", "Glow Active Word" → "Active Word Pulse".
  "Karaoke Word Fill" keeps its name — with Fill highlight it now
  actually fills.
- "Typewriter Cursor" → "Word Typewriter" (no cursor glyph),
  "Letter Stagger Wave" → "Word Stagger Wave" (per word, not per
  letter), "Outline Fill Reveal" → "Outline Word Reveal",
  "Soft Focus In" → "Soft Zoom In" (no blur/focus), "Mask Reveal"
  → "Slide Word Reveal", "Tracking Expand" → "Spread Word Reveal"
  (tracking is never animated), "RGB Glitch Split" → "Glitch
  Swing", "Chromatic Pulse" → "Pulse Zoom", "Camera Shake" →
  "Shaky Zoom", "Neon Flicker" → "Flicker Zoom", "Static Burst" →
  "Burst Jitter", "Static Jitter" → "Drop Jitter", "Tracking Jump"
  → "Jitter Slide", "Flash Exposure" → "Fade Out Zoom",
  "Electric Zap" → "Flicker Swing", "Cinematic Dissolve" →
  "Cinematic Rise", "Wave Ripple" → "Rising Wave", "Curtain Split"
  → "Downward Reveal", "Horizon Reveal" → "Rise & Fall",
  "Golden Hour" → "Slow Rise", "Spotlight" → "Centre Zoom",
  "Zero Gravity Float" → "Weightless Float", "Whip Pan Slide" →
  "Fast Pan Slide".
- Entries whose names already promised the new moves were rewired
  onto them: "Elastic Slam" → Elastic enter, "Stomp Impact" →
  Stomp enter, "Word Bounce" / "Bounce In" / "Reel Bounce In" /
  "Bouncy Jump" / "Bouncy Pop" → Bounce enter, "Cloud Drift" →
  Drift loop.

Presets: revealing presets now bring the read-along behaviour too
(`preset_word_behaviour`): karaoke presets → Fill + Pop,
highlight presets → Travel + Pop, other revealing presets →
Travel + Slide. Wired through `caption_base` (generation, SRT,
script, restyle) and the template-pick path in `studio/text.rs`.
Preset TOML files are untouched.

## 7. What is still impossible (unchanged from the audit)

- **Real blur** (blur-in, "Soft Focus In", background blur): no
  blur channel on `Title`/`TitleStyle`/`Pose`.
- **Text glow / neon glow**: no glow field; the Bright family is
  motion + bright colours only.
- **Per-word independent transforms** (a word scaling, popping or
  sliding as an object): titles are baked once to a static PNG and
  motion is one `Pose` for the whole picture. The per-word slide
  in §3 is a pixel resample, and the per-word "pop" is a fade +
  brightness flash — neither moves or scales a glyph.
- **Karaoke fill in a second colour / active word in an accent
  colour / per-word pill background / underline sweep /
  spotlight**: the shader can brighten and dim, not recolour; the
  plate is one static rectangle behind the whole title.
- **Gradient text, per-letter animation, true 3D** (perspective,
  rotateX/Y), **animated tracking / stroke / plate**: no fields or
  channels for any of them.
- **Per-word scale**: "Active Word Emphasis" brightens and flashes;
  it does not enlarge the word.
- A caption look still varies per lane, not per caption.
- `placing.rs` (plain preset titles, not captions) sets the new
  shader knobs from the preset's *sample* word count, because the
  placed title's text is the sample until the user retypes it; if
  the retyped text has a different word count, the highlight steps
  at the even-split shares, not at the new words' places. Same
  approximation as the even-split reveal it extends.

## 8. UI notes (for the UI stream — no .slint touched)

- The library list still shows name/family/motion/reveal only;
  nothing in Slint shows whether an entry travels or fills. A
  highlight badge on the card would make the two modes visible
  before picking. The pick itself works without it.
- The new moves/loops appear in the motion pickers automatically
  (they list `Move::ALL` / `Cycle::ALL`).
- The API wire `CaptionLook` has no highlight/word-fx fields yet.

## 9. Verification (this VM)

- `cargo test -p concat-core --lib`: 98 passed (new motion +
  RevealMap tests included).
- `cargo test -p concat-doc`: all suites pass (84 lib + 63
  commands incl. the new restyle test + 17 file incl. the new
  round-trip test + the rest).
- `cargo test -p concat-effects --lib`: 80 passed (WGSL compiles
  through naga; catalogue reveal test updated to the new map
  encoding `[0, 128]`).
- Preset harness (`~/workspace/preset-harness/`): **PASS**
  (99 reveal, all animation checks, 0 font failures).
- `cargo fmt -p concat -p concat-core -p concat-doc
  -p concat-effects -p concat-host -p concat-import -p concat-api
  -p concat-render -- --check`: clean.
- Library checked mechanically (script): 116 entries, no duplicate
  names, no duplicate behaviour tuples, every move/loop name the
  engine knows, every revealing entry carries a highlight.
- NOT verified here: the full `concat` GUI crate does not compile
  on this VM (ort-sys download blocked, OOM — as briefed), and
  `concat-host`/`concat-api` checks are blocked behind pre-existing
  `concat-media` ffmpeg errors (`av_frame_side_data_new` /
  `decoded_side_data`, untouched code) plus the same ort-sys block.
  The GitHub build is the final typecheck for the GUI crate, the
  host tests, and `concat-render`'s GPU test (which needs a real
  GPU; its reveal-map assertions were updated to the new encoding
  and gamma, but could not run here). The WGSL itself is validated
  by the effects catalogue test, which compiles it.
