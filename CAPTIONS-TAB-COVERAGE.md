# Captions-tab coverage — CapCut grid vs Cupcat (Stream B3, 2026-11-30)

**Source inventory:** `CAPCUT-FIRSTHAND-ANALYSIS.md` Part 4 (third-pass deep
dive, 30 Nov 2026, 12:34–13:12 UTC), which tested all 67 tiles one by one
on the 10-word caption "Watch this pop and see how the words come alive":
66 effects + the None tile (67 tiles). Part 3's "~69 entries" was an
overcount, corrected here. Verdicts reconciled in
`CAPCUT-CAPTIONS-TAB-SPEC.md` §46 (incl. §46.1 flip-register outcomes and
§46.3 new names), as corrected by Part 4 below.

**Verified vs Part 4 (2026-11-30).** The hold is lifted: every preset in
this table carries a `# Verified vs Part 4 (2026-11-30)` comment and its
mapping was checked against the Part 4 observation. Where Part 4
contradicted a mapping, the preset was corrected (Highlight Slide,
Color Change & Zoom, Typing, Caption Scroll, Bracket Typing, End Color
Change, Yellow Shell, Zoom Out, Flip Discoloration, Spring, Feather,
Bounce Out, Phrase Zoom in) or re-decided (Twist: whole-line, landed as
"Tilted Line"). No PROVISIONAL markers remain.

**How to read the Status column:**

- **LANDED preset `id`** — a `concat.cc-tpl-*` preset file exists on disk
  (orders 700–745) and the preset harness passes for it (reveal count
  129, word-behaviour table, font coverage).
- **LANDED library entry "Name"** — an entry with that name exists in
  `CAPTION_ANIMATIONS` (`src/crates/concat/src/panes/captions.rs`,
  verified by name + tuple on 2026-11-30; 229 entries at the time).
- **† stand-in** — the preset is landed, but the effect's defining half
  (a colour, a per-word scale, a frame, a knob presets cannot route yet)
  is impossible or unbuilt, so the preset renders the closest settled
  mechanism honestly, not the named effect. The per-row note says which
  half is missing.
- **IMPOSSIBLE** — the named visual *is* the missing channel (per-word
  colour, per-word transform, per-word frame, font swap, underline
  animation). No preset, no library entry under that name.
- **NOT YET** — the mechanism is settled and the knob/entry is the only
  gap; the row names it.

**Preset-TOML gap (affects 5 rows):** preset files can only express
`animation` + `reveal` + `highlight` + `word_fx`. They have **no keys**
for `wave`, `word_group`, `slide_alt`, `reverse`, `line_step`,
`scatter`, `side`, `shuffle`, `combo`, `plate_opacity` or `stack` — so
effects whose mechanism lives in one of those knobs can be library
entries but not presets yet. Those rows say so explicitly.

## Totals

| Status | Count |
|---|---|
| LANDED preset (35 Stream B2 orders 710–744 + 3 Stream B orders 704–706 + Tilted Line 745) | 39 |
| of which † stand-ins | 14 |
| LANDED library entry only (no preset — TOML cannot route the knob) | 4 |
| Rows with a library entry at all (19 of the 39 presets + the 4 above) | 23 |
| IMPOSSIBLE | 13 |
| NOT YET | 10 |
| **Total effects** | **66** |
| None tile (not an effect) | 1 |

The 14 † stand-ins: the 11 from B2 (Iridescence, Ripple, Flip
Discoloration, Red Stack, Bracket Typing, Line-by-line Discoloration,
Karaoke Pop, End Color Change, Color Change & Zoom, Word Shrinking,
Zoom in & Color up) plus 3 from B3 — Highlight Slide (the sliding bar
is approximated by the travelling highlight; TOML has no wipe/bar key),
Spring (per-word springing is approximated by the Pop arrival flash),
and Tilted Line (the held tilt is approximated by the Swing entrance).

Note on the B3 recount: Part 4 tested 67 tiles, not ~69 — the total is
66 effects + None. Twist moved IMPOSSIBLE → LANDED (whole-line scope
resolved by Part 4), so IMPOSSIBLE fell 14 → 13 and LANDED presets rose
38 → 39. Spring flipped whole-line → revealing on Part 4's direct
observation of the Captions tile (Part 3's whole-line reading came from
the IN-tab "Spring"); reveal count rose 128 → 129.

## Table (Part 4 grid order)

| # | CapCut effect | Status |
|---|---|---|
| — | None | — (None tile; clears the slot, no preset/entry needed) |
| 1 | Zoom Out | LANDED preset `concat.cc-tpl-zoom-out` (733; ZoomOut + reveal + Travel/Soft) — Part 4: each word starts LARGE and zooms out (shrinks); at ~71% current word "word" was large, by the end last word "alive" was small. Per-word shrink is IMPOSSIBLE (NP-8 skipped), so the whole-line ZoomOut is an approximation |
| 2 | Spring | † LANDED preset `concat.cc-tpl-spring` (734; Elastic enter + reveal + Travel/Pop) — Part 4 CORRECTS the whole-line reading: only the CURRENT word is shown, springing/bouncing into place (at ~70% "words" was the visible word) + LANDED library entry "Spring" (Elastic enter) — per-word spring IMPOSSIBLE; Pop arrival is the stand-in |
| 3 | Bounce Out | LANDED preset `concat.cc-tpl-bounce-out` (735; Bounce exit) + LANDED library entry "Bounce Out" (Fade enter + Bounce exit) — Part 4: words bounce out one by one AS THEY ARE USED; at the end only last word "alive" was visible. Per-word exit IMPOSSIBLE (reveal gates arrival only); whole-line Bounce exit is the stand-in |
| 4 | Rotational Color Cast | IMPOSSIBLE — per-word rotation + hue sweep; no per-word transform, no per-word colour channel. Part 4: whole line, full sentence white at ~72% and at the caption end; NO distinct colour change was visible — observed behaviour is effectively plain white text |
| 5 | Iridescence | † LANDED preset `concat.cc-tpl-iridescence` (718; single-word cycling via reveal + Travel) — rainbow sheen itself IMPOSSIBLE (no gradient/hue channel). Part 4: one word at a time with a rainbow shimmer; words appear and fade, with gaps where nothing is shown (at ~68% no word visible); irregular, no clean word order |
| 6 | Ripple | † LANDED preset `concat.cc-tpl-ripple` (722; staggered rise + Travel stand-in — preset TOML has no `wave` key) + LANDED library entry "Ripple" (wave 0.5, Travel + Soft — the true Ripple). Part 4: whole line in white; words ripple/wave across the line — not visible in a still |
| 7 | Shine II | LANDED preset `concat.cc-tpl-shine-2` (742; Shimmer stand-in; glow/shine skin dropped). Part 4: whole line in white; a shine/glint sweeps across the text — not visible in a still |
| 8 | Ripple II | NOT YET — `wave` knob landed; no library entry or preset yet (same wave mechanism as Ripple). Part 4: whole line in white; a wave/ripple motion — not visible in a still |
| 9 | Border pop-up Ⅱ | IMPOSSIBLE — per-word border/frame; no per-word outline channel. Part 4: whole line in ALL CAPS with a border; active word ("THE" at ~68%) highlighted with a TEAL/CYAN background |
| 10 | Multiline Combo | NOT YET — needs `line_step` knob (not built). Part 4: multiline; full sentence in white across multiple lines; the "combo" (different animations per line) was not distinguishable in a still |
| 11 | Border Pops Up | IMPOSSIBLE — per-word frame; no per-word outline channel (whole-line reading would be `stroke_pop` NP, unobserved). Part 4: whole line in ALL CAPS with a border; active word ("THE" at ~71%) highlighted with a TEAL/CYAN background; looked the same as Ⅱ in the sampled stills |
| 12 | Flip Discoloration | † LANDED preset `concat.cc-tpl-flip-discoloration` (717; whole-line Flip enter + Travel) — colour half IMPOSSIBLE; per-word flip needs unbuilt `WordFx::Flip`. Part 4: each word flips + changes colour, SLOW — at ~12% only "Watch", at ~46–48% only "Watch this" |
| 13 | Messy Stack | IMPOSSIBLE — per-word scattered offsets + rotation; no per-word transform. Part 4: words stack up in a messy pile (overlapping, varied angles); at ~71% top word "words" was legible, earlier words hidden underneath |
| 14 | Waveform Sweep | LANDED preset `concat.cc-tpl-waveform-sweep` (721; Travel + Pop) + LANDED library entries "Highlight Travel" / "Sing-Along Fill". Part 4: words revealed as a wave/waveform sweeps left to right; at ~23% only "Watch this pop" was visible |
| 15 | Yellow Shell | LANDED preset `concat.cc-tpl-yellow-shell` (705, Stream B; yellow plate + reveal) + LANDED library entry "Word Fade" — Part 4: whole line shown; CURRENT word ("the" at ~68%) highlighted YELLOW (a yellow shell/background around the active word). The preset's whole-line yellow plate + Travel is a stand-in only; the plate does not track the active word |
| 16 | Typing | LANDED preset `concat.cc-tpl-typing` (723; word reveal + Travel) + LANDED library entry "Word Typewriter" — per-letter typing IMPOSSIBLE. Part 4: typewriter, letters one by one; at ~60% it read "Watch this pop and see how the wo" (mid-word "wo"); text sits on a BLACK background box, now the preset's whole-line plate |
| 17 | Red Stack | † LANDED preset `concat.cc-tpl-red-stack` (706, Stream B; red fill + plain reveal + Travel) — stacked drop-in needs unbuilt `stack` knob. Part 4: words stack up and are shown in RED; at ~71% "HOW THE WORDS" were visible in red |
| 18 | Verbatim Color | IMPOSSIBLE — colour IS the effect; no per-word colour channel. Part 4: whole line shown; current word ("the" at ~70%) recoloured YELLOW (text colour, no background box) |
| 19 | Text Cluster | NOT YET — needs `scatter` knob (not built). Part 4: text shown in clusters, one group at a time; at ~71% only current word "THE" was legible, in GREEN. `word_group` (groups of N, revealed group-by-group) is a candidate mechanism for a future library entry — it approximates the grouping half only: CapCut's clusters look irregular/semantic, not fixed-N, and the GREEN half is impossible; preset TOML cannot route `word_group` anyway, so no preset here |
| 20 | Highlighting | LANDED preset `concat.cc-tpl-highlighting` (724; Travel + Slide) + LANDED library entry "Highlight Travel". Part 4: whole line shown; one word highlighted YELLOW (the active word); sampled frame showed yellow on the last word "alive" at ~68% — the highlight may follow the video's actual speech rather than the caption's word timing, or the word was misread at this size. The YELLOW colour is IMPOSSIBLE; travelling brighten is the stand-in |
| 21 | Beats | LANDED preset `concat.cc-tpl-beats` (740; Heartbeat + Travel + Pop) + LANDED library entry "Active Word Pulse" — music-tempo locking NOT covered (no audio channel). Part 4: words pop/bounce in on the beat; slow — at ~46% only "Watch this" was legible |
| 22 | Big Firm | LANDED preset `concat.cc-tpl-big-firm` (741; ZoomIn + Travel + Pop) + LANDED library entry "Word Zoom". Part 4: each word shown BIG and FIRM (large, bold) one at a time; at ~72% "COME" was the visible word, large and bold |
| 23 | Teleportation | LANDED preset `concat.cc-tpl-word-jump` (736; honest name "Word Jump", Pop + reveal stand-in — nothing teleports). Part 4: cumulative; each word TELEPORTS in (appears instantly at its final position, no slide/fade); at ~60% words 1–7 were visible |
| 24 | Random Combo | NOT YET — needs `combo` / `WordFx::Combo` knob (not built). Part 4: each word animates with a randomly chosen effect; at ~70% "THE WORDS" were visible in varied sizes/positions |
| 25 | Clockwise | IMPOSSIBLE — per-word rotation; no per-word transform. Part 4: each word ROTATES clockwise into place; at ~12% not clearly legible (first word mid-rotation) |
| 26 | Main Subject | IMPOSSIBLE — semantic emphasis word + per-word colour/size; no emphasis picker, no per-word colour/scale. Part 4: the "main subject" (key) words are emphasised; at ~57% "SEE HOW" were shown in a gold/yellow tint |
| 27 | Underscore | IMPOSSIBLE — no underline animation channel. Part 4: whole line in white with an UNDERSCORE (horizontal underline) drawn beneath the words |
| 28 | Interlace Slide | LANDED library entry "Interlace Slide" (`slide_alt`) — no preset (preset TOML has no `slide_alt` key). Part 4: words SLIDE in from alternating sides (interlaced); current word highlighted YELLOW; at ~58% "words" was the yellow word |
| 29 | Side Insert | NOT YET — needs `side` knob, per-word horizontal slide (not built). Part 4: each word INSERTED from the SIDE (slides in horizontally); at ~69% "SEE HOW" were the visible words |
| 30 | Flip | NOT YET — needs `WordFx::Flip` / `flip` knob (not built); the library entry "Flip" is whole-line only (Flip enter + Spin loop, no reveal), not this effect. Part 4: each word FLIPS (rotates/flips over, like a card) into place; at ~68% "HOW THE" were visible |
| 31 | Layered Fade | LANDED preset `concat.cc-tpl-layered-fade` (737; Travel + Soft) + LANDED library entry "Word Fade". Part 4: words FADE in, layered; at ~69% "THE WORDS COME" were visible (earlier words had faded out) |
| 32 | 2 Plus 1 | LANDED library entry "2 Plus 1" (`word_group` 2) — no preset (preset TOML has no `word_group` key). Part 4: words shown in a "2 plus 1" grouping (two words, then one); at ~70% "THE WORDS" were visible |
| 33 | Cross Combo | LANDED library entry "Cross Combo" (`slide_alt`) — no preset (preset TOML has no `slide_alt` key). Part 4: words CROSS over each other; current word highlighted YELLOW; at ~71% "words" was the yellow word |
| 34 | Multi Fonts | IMPOSSIBLE — font swap is baked at paint time; no per-frame re-paint path. Part 4: whole line; words rendered in MULTIPLE FONTS (different typefaces); at ~69% the caption was in ALL CAPS in a bold condensed sans-serif |
| 35 | Graded Swap | IMPOSSIBLE — graded colour scale walked word by word; no per-word colour channel. Part 4: words SWAP (exchange positions), graded/gradual; at ~72% "THE WORDS" were visible |
| 36 | Shimmer | LANDED preset `concat.cc-tpl-shimmer` (726; Fade + Shimmer loop) + LANDED library entry "Shimmer Fade". Part 4: whole line; full sentence shown and it SHIMMERS (sparkles/glitters); at ~35% the sentence was visible; in a still it reads as plain white text |
| 37 | Highlight Slide | † LANDED preset `concat.cc-tpl-highlight-slide` (716; Travel + Slide) + LANDED library entry "Highlight Travel" — Part 4 RESOLVES the Part 3 uncertainty: a dark/black background bar SLIDES left to right across the line, and the words under it are white-on-black (at ~79% the bar covered most of the line). It is NOT a travelling bright word. TOML has no wipe/bar key, so the travelling highlight approximates the bar; a wipe-based library entry would be closer (not built — out of scope for B3) |
| 38 | Random Paste | NOT YET — needs `shuffle` knob (not built). Part 4: words PASTED in a RANDOM order (not left-to-right); at ~68% "SEE" and "WORDS" were visible in YELLOW (out of order) |
| 39 | Combo Paste | NOT YET — needs combined `WordFx` (Pop+Slide on one word; `WordFx` is a single enum today). Part 4: words PASTED in (a combination of paste styles); at ~68% "THE WORDS" were visible in YELLOW |
| 40 | Quick Erase | LANDED library entry "Quick Erase" (`reveal_reverse`) — no preset (preset TOML has no `reverse` key). Part 4: whole line in white; text is QUICKLY ERASED (wiped away); the erase is a wiping motion |
| 41 | Bracket Typing | † LANDED preset `concat.cc-tpl-bracket-typing` (713; word reveal + Travel + Slide) — bracket frame IMPOSSIBLE (no per-word frame channel); typing is word-level, not per-letter. Part 4: brackets hold WORDS 5–8, typed letter by letter — at ~71% the bracket read "[ see how the wo ]" |
| 42 | Feather | LANDED preset `concat.cc-tpl-feather` (738; Travel + Soft) + LANDED library entry "Word Fade" — Part 4 DID observe feathered (soft, slightly blurred) edges on the whole line; a blurred glyph edge stays IMPOSSIBLE (no blur), so this is the soft-fade reading, not a real feather |
| 43 | Glitch Shift | LANDED preset `concat.cc-tpl-glitch-shift` (727; Jitter stand-in) — RGB/channel split IMPOSSIBLE. Part 4: text GLITCHES and SHIFTS (RGB-split, horizontal displacement); at ~59% "Watch th" was the legible (glitched) text |
| 44 | Expand | LANDED preset `concat.cc-tpl-expand` (739; ZoomIn + Travel + Pop) + LANDED library entries "Zoom In" / "Word Zoom" — animated tracking widen would be IMPOSSIBLE. Part 4: words EXPAND (grow larger / spread out); at ~71% "how the words" were visible, expanded |
| 45 | Line-by-line Discoloration | † LANDED preset `concat.cc-tpl-line-discoloration` (714; Travel stand-in) — YELLOW colour IMPOSSIBLE; `line_step` knob not built yet, so this is brightness per line, not a colour change. Part 4: LINE-by-line confirmed — at ~71% line 1 ("Watch this pop and see") was YELLOW and line 2 ("how the words come") was WHITE |
| 46 | Karaoke Pop | † LANDED preset `concat.cc-tpl-karaoke-pop` (710; Fill + Pop) + LANDED library entries "Karaoke Word Fill" / "Word Pop" / "Sing-Along Fill" — GREEN active word IMPOSSIBLE (brighten/dim stand-in); true per-glyph scale unverified. Part 4: cumulative; each word POPS in karaoke-style, active word highlighted GREEN; at ~71% words 1–7 were visible |
| 47 | Green Text | LANDED preset `concat.cc-tpl-green-text` (704, Stream B; static green fill STYLE) — the travelling-green animation is IMPOSSIBLE (no per-word colour channel). Part 4: ACTIVE word shown in GREEN; at ~69% "the" was the green word |
| 48 | End Color Change | † LANDED preset `concat.cc-tpl-end-color-change` (715; Fill stand-in, final word brightest via flash) — YELLOW colour change IMPOSSIBLE. Part 4: END word changes colour to YELLOW; at ~71% "come" was yellow (Part 3: "pop" yellow at 0.5 s on the 3-word caption). Whether "end" means the last word of the caption or of the line was NOT fully resolved — still open |
| 49 | Word Zoom | LANDED preset `concat.cc-tpl-word-zoom` (725; ZoomIn + Travel + Pop) + LANDED library entry "Word Zoom". Part 4: ACTIVE word ZOOMS (enlarges) and is coloured YELLOW; at ~79% "WORDS" was large and yellow |
| 50 | Flashback | LANDED preset `concat.cc-tpl-flash-back` (732; honest name "Flash Back", Fade + Flash stand-in). Part 4: cumulative; words FLASH and earlier words FLASH BACK (reappear); at ~69% words 1–8 were visible in white |
| 51 | Color Change & Zoom | † LANDED preset `concat.cc-tpl-color-change-zoom` (719; ZoomIn + Travel) — YELLOW colour IMPOSSIBLE. Part 4 CORRECTS the Part 3 whole-line reading: PROGRESSIVE word-by-word — words in progress turn yellow and zoom, earlier words white and normal size (at ~71% "see how the words" were yellow and zoomed) |
| 52 | Word Shrinking | † LANDED preset `concat.cc-tpl-word-shrinking` (712; single-active-word reveal + Travel) — the shrink itself IMPOSSIBLE without per-word scale (NP-8, RevealMap v2, not built). Part 4: cumulative; ACTIVE word is GREEN and SHRINKS as it is used up; at ~72% "the" was green and shrinking |
| 53 | Verbatim Color II | IMPOSSIBLE — same as Verbatim Color. Part 4: current words/phrase coloured YELLOW; at ~69% "the words come" were yellow — a WIDER GROUP than Verbatim Color, which coloured a single word |
| 54 | Caption Scroll | LANDED preset `concat.cc-tpl-caption-scroll` (728; SlideUp + reveal + Travel). Part 4: caption SCROLLS (text scrolls/moves); at ~69% "the words come" were visible in white on a BLACK background box, now the preset's whole-line plate |
| 55 | Twist | † LANDED preset `concat.cc-tpl-tilted-line` (745, Stream B3; honest name "Tilted Line", Swing enter, whole-line) — Part 4 CORRECTS the scope: Twist is WHOLE-LINE (text twisted/rotated at an angle, full sentence visible, slightly twisted at ~68%), NOT per-word, so it is a whole-line stand-in, not IMPOSSIBLE. The HELD tilt is IMPOSSIBLE (no preset key holds a static rotation); the line rests flat after the swing |
| 56 | Color Overlay | IMPOSSIBLE — colour overlay; no per-word colour channel. Part 4: whole line; full sentence overlaid with a COLOUR (YELLOW) — the whole visible text is yellow, not just the active word |
| 57 | Multiline Combo II | NOT YET — needs `line_step` knob (not built). Part 4: multiline; full sentence in ALL CAPS across multiple lines; at ~68% "WATCH THIS / SEE HOW / THE" were visible |
| 58 | Border pop-up Ⅲ | IMPOSSIBLE — per-word border; no per-word outline channel. Part 4: whole line in ALL CAPS with a border; active word ("THE" at ~68%) highlighted with a PURPLE/MAGENTA background — this is what distinguishes Ⅲ from Ⅱ |
| 59 | Background Fade | NOT YET — needs `plate_opacity` knob (not built). Part 4: BACKGROUND behind the text FADES in (a coloured background box); at ~69% "see how the words" were in white on a PURPLE/MAGENTA background |
| 60 | Slight Stretch | LANDED preset `concat.cc-tpl-slight-stretch` (743; whole-line Squash) + LANDED library entry "Liquid Stretch" — per-word stretch IMPOSSIBLE. Part 4: the ACTIVE word is SLIGHTLY STRETCHED (horizontally elongated); at ~69% "words" was the visible word, slightly stretched; the preset's whole-line squash is the stand-in for that per-word stretch |
| 61 | Spin and bounce | LANDED preset `concat.cc-tpl-spin-bounce` (720; Spin enter + Bounce exit, whole-line) — no Spin+Bounce library tuple exists. Part 4: words SPIN (rotate) and BOUNCE (up and down) into place; at ~71% "see how the words" were visible in white (motion not captured in a still) |
| 62 | Word Amplification II | LANDED preset `concat.cc-tpl-word-amplify` (729; honest name "Word Amplify", ZoomIn + Travel + Pop) + LANDED library entry "Word Zoom". Part 4: whole line; full sentence shown and ACTIVE word AMPLIFIED (enlarged) within the line; at ~71% the amplification was not strongly distinguishable at this preview size |
| 63 | Shake left and right | LANDED preset `concat.cc-tpl-side-shake` (730; honest name "Side Shake", Jitter stand-in) — chromatic fringing dropped. Part 4: text SHAKES left and right (rapid horizontal vibration); at ~69% "pop and see how the words" were visible in white (motion not captured in a still) |
| 64 | Phrase Zoom in | LANDED preset `concat.cc-tpl-phrase-zoom-in` (731; whole-line ZoomIn) + LANDED library entry "Zoom In". Part 4: phrase by phrase; current PHRASE (a group of words) ZOOMS IN (enlarges); at ~71% "the words come" was the zoomed-in phrase. The preset's whole-line zoom is a stand-in for that per-phrase zoom (preset TOML has no grouping key) |
| 65 | Zoom in & Color up | † LANDED preset `concat.cc-tpl-zoom-in-color-up` (711; ZoomIn + Travel + flash stand-in) — GREEN colour IMPOSSIBLE. Part 4: ACTIVE word ZOOMS IN (enlarges) and COLOURS UP (turns bright GREEN); at ~79% "words" was large and bright green |
| 66 | Copybook | LANDED preset `concat.cc-tpl-copybook` (744; handwriting STYLE preset, Caveat Brush — not an animation). Part 4: whole line in a copybook (handwriting) font |

## Not in the grid (named in the brief, for completeness)

| Name | Status |
|---|---|
| Font Cycle | IMPOSSIBLE — font swap is baked at paint time (Loop-tab effect, not a Captions-tab grid entry; listed because the brief names it) |

## Cross-checks done 2026-11-30 (Stream B3)

- Every LANDED preset row was verified against the file on disk
  (`src/crates/concat/text-presets/concat.cc-tpl-*/preset.toml`, orders
  700–745, no duplicate orders or ids; reveal=true count 129).
- Every LANDED library-entry row was verified by name + tuple in
  `CAPTION_ANIMATIONS` (`panes/captions.rs`); the absence of a
  Spin+Bounce tuple and of a "Zoom Out" entry was checked mechanically.
- `effect.toml` / `effect.wgsl` knob inventory carried from B2 (not
  re-checked in B3): `wave`, `word_group`, `slide_alt`, `reverse`,
  `wipe` params exist; `ripple`, `scatter`, `stack`, `shuffle`,
  `combo`, `line_step`, `plate_opacity`, `flip` (word-level) do not.
- Preset harness: **PASS** (reveal 129, 0 mismatches, 0 unknown
  animation names, 0 unknown highlight/word_fx words, 0 font failures).
- B3 changes verified by re-read after editing: all 35 B2 presets carry
  the Verified note and no PROVISIONAL marker remains; Typing and
  Caption Scroll gained a black `background` plate; Spring flipped to
  reveal + Travel/Pop; Tilted Line (745) is new with Swing enter.
- Known live gap found during B2 (not fixed here — Stream D2 owns the
  files): the `word_fx` TOML key was silently ignored by the parser
  (serde `camelCase` rename; fixed with an alias in `presets.rs`), and
  the app's `caption_base` (`panes/captions.rs:1004`) and template-pick
  path (`studio/text.rs:414`) still derive read-along behaviour from
  the preset **id**, not from the preset's own `highlight`/`word_fx`
  fields — so a picked template's Soft/Pop choice does not reach the
  render until those two call sites use `preset.highlight`/
  `preset.word_fx`.
