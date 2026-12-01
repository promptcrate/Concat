# Preview-system audit — every preview surface in Cupcat: PLAYS vs FROZEN

**Status: AUDIT ONLY — no code changed, nothing committed or pushed.**
**Date:** 2026-11-30. **Repo:** `~/workspace/concat`, branch `cupcat-rename-anim`,
HEAD `5df09b8b` (Build #11 part 1). Part 2 stream; part 1 is not touched here.
**Sources read first:** `CAPCUT-FIRSTHAND-ANALYSIS.md` Parts 5–7 (CapCut web-editor
study, passes 4–6) and `EFFECTS-TRANSITIONS-PREP-MAP.md` (§§5–7).

## 0. The tension, stated honestly

Parts 5–7 found that in CapCut's **web editor** every thumbnail is a **still**:
effects, transitions, text-animation ("ABC123") and footage-animation tiles
"do NOT auto-play or loop" across ~25 minutes of screenshots, with lazy grey
placeholders until loaded (Part 5 §(e)); hover-to-animate was **never tested**.
The user's order, however, is about CapCut's **installed app**, where previews
play — and the user is the authority on the installed app. This audit therefore
does **not** use the web-editor stills finding to argue for frozen previews:
the target is PLAYING previews everywhere a CapCut installed-app tile plays,
and every FROZEN row below is a gap to close, not a defence.

What the study *does* settle, and this audit relies on: tile clicks seek the
playhead to the clip start and start playback (Parts 4–6 working notes); audio
rows preview in-row with a progress slider (Part 6 §(e)); template tiles apply
on click with no preview dialog (Part 6 §(f)); sticker animation was **not**
established by a watched playback (Part 6 §(a), Part 7 §(c) — static on the
evidence, with the caveat that overlay clips did not composite into the
captured frames).

Method: every row below was traced to its Slint component and, where it
matters, to the Rust that feeds it (frame lists, timers, file paths on disk).
No GUI was run — see §4.

## 1. The table

Verdicts: **PLAYS** — the surface animates in the app as built.
**PLAYS (conditional)** — animates only once a stated precondition holds.
**FROZEN** — a still (or a name) where motion is the CapCut behaviour.
**N/A** — not a preview surface at all (a source still, a control, dead code).

### 1a. Motion / animation tiles

| # | Surface | Where it lives | Verdict | Mechanism if it plays / what would make it play |
|---|---|---|---|---|
| 1 | MotionCards — footage In/Out/Loop (+ Combo) tiles, clip inspector Animate panel | `ui/inspector/motion-picker.slint` `MotionCard` + `MotionPicker`; panel `ui/inspector/clip-inspector.slint:3287` `AnimatePanel`; desktop + phone (`ui/phone/editor.slint:1567` sheet `clip-animate`, same component) | **PLAYS** | 33 ms Slint `Timer`, `playing = hovered OR selected`, frames from `MotionTiles` (`src/motion_tiles.rs`: enter 20 moving + 14 resting, exit 7 rest + 21 going + 7 gone, loop 60 frames = two 1 s laps, all sampled from `concat_core::motion` at 1/30 s). Picture = the selected clip's own thumbnail (`selected.motion-thumb`, `studio/inspector.rs:669` `selected_clip_thumbnail` — video/image media only, via `media.thumbs`) with `ui/assets/motion-still.jpg` as fallback. Nothing to fix on the motion side. |
| 2 | MotionCards — Captions page lane-look In/Out/Loop pickers ("the pickers below" the library rows) | `ui/workspace/media-pane.slint:2108,2120,2129` (`MotionPicker`, same component as #1) | **PLAYS** | Same 33 ms timer + `MotionTiles` frames as #1. Picture is the staged two-men still `ui/assets/captions-still.jpg` (not the clip panel's motion still, deliberately, so the two pickers don't show pixel-identical tiles). Nothing to fix on the motion side. |
| 3 | Footage Combo tab (25 named entries) | `clip-inspector.slint:3413-3475` `AnimatePanel`, page 2 `is-footage`: `MotionPicker` over `combo-tiles` (each entry replays one `MotionTiles.cycle` card) | **PLAYS** | Same mechanism as #1; several entries share one Cycle card by design. Nothing to fix. |
| 4 | CaptionAnimRow — Captions page Animations tab, 4 sub-tabs (In / Out / Loop / Captions) | `ui/dialogs/captions.slint:134` `CaptionAnimRow`; used `media-pane.slint:2044,2060,2076,2092` | **PLAYS** | 33 ms `Timer`, `running` whenever the entry has motion frames, a highlight, or a reveal. Frames = the slot's own `MotionTile` (`slot` 0/1/2/3 picks enter/exit/cycle/enter-fallback). The preview is the caption's **real words** word-by-word: `CaptionAnimation.preview-words` published by Rust (`src/panes/captions.rs:196` `preview_words` — selected caption's words, else first caption's on the first caption lane, capped to fit, falling back to sample words "Watch this pop" with `preview-words-real = false` where there is no caption; refreshed in `studio/keyframes.rs:2113-2129` only when the words change). TRAVEL lights one live word, FILL leaves revealed words lit, plain reveal hides unarrived words. Honest limit, kept in the code: no per-word colour channel, so CapCut's green/yellow active word is a brighten/dim stand-in only (live word `#c7d2fe` at full opacity vs `#818cf8` at 0.45), and no per-word scale. |
| 5 | CaptionAnimRow — inspector Animate panel, text clips (3 tabs, no Captions tab) | `clip-inspector.slint:3543,3568,3593` (text branch of `AnimatePanel`); `CaptionNoneRow` clears | **PLAYS** | Same component and mechanism as #4; `current` is the clip's own `motion-library`, not the lane's. Caveat in the code: a plain title has nowhere to keep the read-along half, so the clip renders its whole line at once — the row previews more than the clip does. |
| 6 | TextMotionCard / TextMotionPicker — "ABC123" glyph cards | `ui/inspector/text-motion-picker.slint:30,135` | **N/A (dead code that plays)** | The component itself PLAYS (33 ms timer, same `MotionTiles` frames, "ABC123" sample exactly as CapCut's text tiles show, Part 5 §(c)). But **no live surface instantiates it**: the header comment says the AnimatePanel's text branches no longer show it — text clips browse the caption-library rows instead (rows #4–5) — and a repo-wide grep finds no `TextMotionPicker`/`TextMotionCard` use outside its own file. It is a finished, unused variant. To make it user-visible it would need to be wired back into a text picker; as it stands it counts for nothing in the app. |
| 7 | Text preset cards — PresetCard / PresetGrid (646 preset dirs) | `ui/workspace/media-pane.slint:1113` `PresetCard`, `:1599` `PresetGrid`; data `ui/inspector/style-picker.slint` `TextPresetData` (`enter-place` / `cycle-place`); used on the Text page (`media-pane.slint:1987`), the Captions Templates tab (`:3243`, studio look), and the phone (`phone/editor.slint:1339`) | **PLAYS (626 of 646)** | 33 ms `Timer`, `running` whenever frames exist — and it runs **always, not only on hover**: the card loops its preset's own entrance (falls back to its loop), holding its rest at the end, then going round again. Sample is the preset's own `sample` ("Aa" by default, `src/presets.rs:103,547`). **20 of 646 presets have neither an entrance nor a loop** (counted from `text-presets/*/preset.toml`: 615 with `enter`, 124 with `cycle`, 626 with either) — those 20 cards are stills by data, not by mechanism. Fix: give those 20 an entrance (or a loop) in their preset files; no code change needed. |
| 8 | Footage preset rows — AnimatePanel "presets" list (Gentle Fade, Soft Rise, …) | `clip-inspector.slint:3476-3500` (`for i in root.presets.length + 1: Rectangle` with a text label only) | **FROZEN** | Text-only rectangles; no picture, no timer, no pose. A preset pick sets all three slots at once, so the row *could* play the preset's entrance the way `PresetCard` does (row #7) — the data (enter/exit/loop) is already in `panes/footage_presets.rs`. Needs a `PresetCard`-style animated row, or reuse of `MotionCard` with the preset's enter tile. |

### 1b. Transitions

| # | Surface | Where it lives | Verdict | Mechanism if it plays / what would make it play |
|---|---|---|---|---|
| 9 | Transition shelf — desktop (Transitions page) | `ui/inspector/transition-card.slint:174` `TransitionShelf` + `TransitionCard`; used `media-pane.slint:3280` | **PLAYS (conditional)** | 33 ms `Timer`, `playing = hovered OR selected`, looping 12 frames (`TRANSITION_FRAMES`, `concat-host/src/cards.rs:76`) rendered at progress 0→1 through the real `TransitionPass` (`draw_cut_at` / `draw_frames`, `cards.rs:442-470`), resting on the mid-cut still (`CUT_AT = 0.4`) otherwise. **Condition — the frames exist only after a local card round, never from the bundle:** `src/transition_frames.rs` reads frames from the app-data cards dir on disk (`Studio::cards_dir`), "never from the bundle: the bundled cards are stills only, and the frames exist only where a round has drawn them". `draw_all` draws a transition's frames in the same round as its still (`cards.rs:566-575`), and `cards_arrived` refreshes the `TransitionFrames` global when a round finishes (`src/studio/speech.rs:71`). Verified on disk: all 31 transition packages have a bundled **still** (`src/crates/concat/cards/*.jpg`, 31/31), and **zero** bundled `-fNN` frame files — so a fresh install, or any machine whose card round has not run/drawn yet (software-only adapters draw nothing unless `CONCAT_REQUIRE_GPU` is set), shows a shelf of stills until the first round completes. The mechanism is complete; the gap is the cold-start window, not the player. |
| 10 | Transition shelf — phone editor | `ui/phone/editor.slint:1504-1522` (`ShelfGrid` with `entries: Editor.catalogue-transitions`, `auditions: false`) | **FROZEN** | Still uses the generic `ShelfGrid` stills (the same `CatalogueCard` as row #12), per Stream 3 — confirmed. No `TransitionShelf`/`TransitionCard` is used on the phone. Fix: use `TransitionShelf` in the phone's transitions sheet exactly as the desktop does (`media-pane.slint:3280`); the `TransitionFrames` global is app-wide, so no new Rust is needed. |

### 1c. Effect / filter / LUT / adjustment shelves (CatalogueCard)

| # | Surface | Where it lives | Verdict | Mechanism if it plays / what would make it play |
|---|---|---|---|---|
| 11 | Effect + filter + LUT shelf cards (133 bundled JPGs) | `ui/workspace/media-pane.slint:912` `CatalogueCard`, `:1258` `ShelfGrid`; effects tab `:3310`, filters tab `:3359`, LUTs `:3406`; art via `package_art()` (`src/studio.rs:1558-1576`: author's `preview.png` → drawn card → `bundled_card()` → empty/sparkle); drawn by `concat-host/src/cards.rs` (`draw_all`, `Card::of`) from `card-still.jpg` at `MOMENT = 0.9 s` (or a `[card]` override) | **FROZEN** | One still JPEG per package, drawn once on a background thread. The card is the shader run once over the still — correct for a look/grade, frozen for anything time-based. Two hover decorations exist and must not be mistaken for playback: a sweep/wipe overlay on transition-glyph cards and a shimmer gradient on sparkle-glyph cards (`media-pane.slint:1021-1049`, `animate sweep 1.2 s` / `animate shimmer 1.5 s`, hover only) — they move a highlight across the tile, not the picture. **Time-based families that would visibly move if multi-framed:** 8 packages carry an explicit `[card] moment` override because their look is moment-critical — `beat-pulse` 0.02, `beat-shake` 0.04, `flash` 0.08, `impact` 0.06, `rgb-flash` 0.03, `strobe` 0.02, `zoom-pulse` 0.03 (plus `film-burn` progress 0.15, `flash-transition` progress 0.42) — and the name-evident time-based set is wider: `flicker`, `glitch`, `glitch-warp`, `prism-shake`, `shake`, `spin`, `throb`-family. A shader-level count of time-varying packages was not completed (31 WGSL files mention `moment`/`time`, many only in comments) — that count is itself a backlog item. Fix: multi-moment cards for the time-based family, reusing the transition-frames mechanism (render N moments, cycle on a 33 ms timer); stills stay as first frame/fallback. Lowest priority per the prep map (§7). |
| 12 | Effect/filter audition — click shows the look over the monitor | `ShelfGrid` `auditions: true` (effects `:3310`, filters `:3359`); Rust `studio/placing.rs:803` `audition_catalogue`, `studio/monitor.rs:102` (auditioned filter composited as a top layer into the frame being rendered) | **FROZEN as a card; live on the monitor** | The card itself never moves; the *audition* is a static look applied to whatever frame the monitor currently shows. If the monitor is already playing, the auditioned look rides the moving picture — but that motion is the monitor's (row #20), not the card's. No card-side fix applies; the card's job is done once the monitor shows the look. |
| 13 | Audio-effect shelf — compact name-only cards | `media-pane.slint:3310` (`compact: root.audio-shelf`, glyph waveform); 25 audio packages, no WGSL, no cards by design | **FROZEN (no picture, by design)** | Compact cards show the name only (`ShelfGrid` `compact`, half-height). A click applies the effect to the selected clip — there is no in-shelf audio preview. Fix if wanted: an in-row play button like `SoundRow` (row #17) that previews the voice change; that needs a preview path for a chain effect, which does not exist today. |
| 14 | Adjustment layer card | `media-pane.slint:1335` `AdjustmentShelf` (single `CatalogueCard`, `art: root.adjustment-art`) | **FROZEN** | One still (the colour panel's package at defaults). Same fix as row #11 if the adjustment's look is time-based — it is not, today (a static grade), so this is the lowest-priority frozen card. |
| 15 | `concat.caption-reveal` — the one visual package with no card at all | `cards.rs` `Card::of` returns None (its pass needs a runtime reveal map); test comment `cards.rs:807` | **FROZEN (sparkle placeholder)** | Shows the sparkle glyph until its `Card::of` path is fixed (synthetic reveal map in `cards.rs`, prep-map §8 step 2). Bundled count is 133 cards for 158 packages (45 effect + 57 filter + 31 transition + 25 audio): the 25 audio packages have no cards by design, and `caption-reveal` is the only visual package without one. |

### 1d. Media bin, audio library, timeline, monitor

| # | Surface | Where it lives | Verdict | Mechanism if it plays / what would make it play |
|---|---|---|---|---|
| 16 | Media bin cards — video / image thumbnails | `ui/workspace/media-pane.slint:407` `MediaCard`; thumb from `host.rs:756` `{stem}.thumb.jpg` cache; used on desktop (`MediaGrid :3116`) and phone | **FROZEN (as a card)** | A single still thumbnail (16:9 tile, `image-fit: cover`), with a duration stamp and a preparing-progress line. The card does not play — but a plain click **does** play the file: `panes/media_bin.rs:154` → `studio.preview_media` (`src/source.rs:95`): a picture goes on the monitor paused at its start, a sound starts playing at once (`source_toggle`). Play/space then plays the picture through the monitor (row #20). So the bin's preview is the monitor, not the card — correct behaviour, no card-side fix. (CapCut's bin tiles are likewise stills.) |
| 17 | SoundRow — Audio page (Mine + Cupcat shelves) | `ui/workspace/audio-page.slint:129` `SoundRow`, `SoundList`; desktop + phone (`touch-sized`) | **PLAYS (audio)** | A click plays/pauses the sound (`Sounds.preview` → `studio.preview_file`, `source.rs:155`); the row shows current/total time (CapCut-style, Part 6 §(e)), a waveform, a progress line along its foot, and a **scrubber** — press/drag along the bottom 10 px seeks (`SourcePreview.seek`). This is the app's best in-row preview. Nothing to fix. |
| 18 | MediaCard audio — play/pause in the bin | `media-pane.slint:613-646` (progress line + centred play/pause circle when `SourcePreview.row == item.id` and kind is audio) | **PLAYS (audio)** | Same `SourcePreview` transport as row #17: a bin audio card click plays through the speakers, a second click pauses. Nothing to fix. |
| 19 | Timeline clip thumbnails — filmstrip | `ui/timeline/lanes.slint:329-390` (filmstrip `Image` tiles with `source-clip-x` picking the frame under each tile's midpoint) | **FROZEN (by design)** | A positional strip: each tile is one frame of the clip at the body's height, re-picked on zoom, never animated (no `Timer`). Animating it would fight its job (showing *where* in the clip the lane is). CapCut's timeline is likewise a still strip. Not a backlog item — listed so the audit is exhaustive. |
| 20 | Main preview / monitor — and tile-click seek + play | `ui/workspace/preview-pane.slint` (frame `Image`, play button `play-toggled`); transport `src/studio/monitor.rs:178` `play_toggle`, `:290` `seek`, `:319` `preview_from` | **PLAYS** | **Call path traced:** a motion pick (`studio/inspector.rs:125`, `is_motion_pick`, None excluded) and a caption-library pick (`inspector.rs:876-886` `preview_caption_animation`, first caption on any caption lane) both call `preview_from(start)`; `preview_from` does `seek(start)` then `play_toggle()` if not already playing. `play_toggle` is the **same** transport the monitor's play button (`lib.rs:1818` `on_play_toggled`) and the keymap's Space (`lib.rs:2246`) use: `host.playback.play(playhead)`, an 8 ms transport timer following the audio clock, frame-accurate `request_preview`. So a tile click demonstrably reuses the normal transport — the evidence the installed app will play from the tile, not a separate preview path. Two honest limits: if a voiceover take holds the playhead, `seek` refuses and `play_toggle` hands the press to the take (`monitor.rs:313-322`); and playing from the tail rewinds to 0 (`monitor.rs:200-204`). |
| 21 | Source preview on the monitor (bin card clicked) | `src/source.rs:93-149` `preview_media`; `ui/workspace/source-preview.slint` `SourcePreview` global | **PLAYS (once started)** | Picture goes on the monitor **paused at its start** (deliberate: "paused at its start, with a chip that names it; Play and Space play it" — `source.rs:8`); a sound auto-plays. The monitor then plays through the same transport as row #20. The paused-first-frame on click matches an editor's source monitor; auto-playing video on click would be the only change, and it is a behaviour choice, not a missing mechanism. |

### 1e. Stickers, shapes, templates, voices, pickers

| # | Surface | Where it lives | Verdict | Mechanism if it plays / what would make it play |
|---|---|---|---|---|
| 22 | Sticker tiles | `ui/workspace/stickers.slint` (`StickersPanel`; static PNGs, e.g. `assets/stickers/subscribe.png`, `yes-burst.png`, `sparkles.png`); placed as ~1.5 s overlay clips (`media-pane.slint:3263` area) | **FROZEN** | Plain `Image` tiles, no `Timer`, no frames. The file's own header says it: CapCut's sticker animation was never established by a watched playback (Parts 6–7), so nothing here assumes it. Fix: only if a sticker asset is itself animated — the tiles would need an animated-image source (no such asset exists in the app today) or a `MotionCard`-style pose loop; the placed overlay clip's own motion comes from the Animate panel (row #1), not the tile. |
| 23 | Shape cards | `media-pane.slint:1643` `ShapeCard` (lucide outline `Path` on a square tile) | **FROZEN (static by design)** | A static outline; the colour is the clip's to set. There is nothing time-based in a shape to preview — the lowest-priority frozen surface, arguably N/A. Listed for exhaustiveness. |
| 24 | Template rows (built-in templates) | `ui/workspace/media-pane.slint:48` `TemplateCardData`, `:1792` `TemplateRow`; listed `:3440` | **FROZEN** | Text-only rows: slot glyph + name + blurb + duration/slots. No thumbnail at all — deliberately, matching CapCut's click-applies-with-no-preview-dialog behaviour (Part 6 §(f)). Fix if wanted: a thumbnail (a rendered frame of the template's first slot) — but a template is a multi-clip sequence, so a single still would misrepresent it; an animated thumbnail would need the template's own frames rendered. This is the biggest *visible* frozen surface after the phone transitions shelf: templates are a first-class page with zero imagery. |
| 25 | Voice rows (Voices shelf) | `ui/workspace/audio-page.slint:VoiceRow` (avatar + name + detail; click opens Text to speech) | **FROZEN (no voice preview)** | No audio preview: a click opens TTS on the voice, it does not play a sample. `Sounds.voices-ready` gates whether built-in voices can be heard at all. Fix: a play button per row using the voice model to speak a sample line (needs the TTS path to render a preview utterance; `voices-ready` false means nothing to play). |
| 26 | StylePicker rows (preset dropdown in dialogs) | `ui/inspector/style-picker.slint` `PresetSwatch` (static "Aa" sample in its look) | **FROZEN** | The dropdown rows are stills — the same preset drawn statically — while the shelf cards for the *same* presets play (row #7). Fix: reuse the `PresetCard` timer in the swatch, or accept the dropdown as a compact list (CapCut's style tiles are also unnamed stills in the Basic/Presets rail, Part 1 §2 — though its Animation tiles animate). Low priority: the shelf is the browsing surface, the dropdown is a picker. |
| 27 | Mask shape tiles (phone) | `ui/phone/editor.slint:172` `PhoneMaskPanel` (shapes as a row of icon tiles) | **FROZEN (static by design)** | Icon tiles for None/Horizontal/Mirror/Circle/Rectangle/Heart/Stars. A mask shape has no motion to preview; the effect is visible live on the monitor when picked. Not a backlog item. |
| 28 | Speed curve presets | `ui/inspector/clip-inspector.slint:1323` `SpeedPanel` (Normal/Curve `SegmentedControl`, preset names via `SpeedRamp.preset-names`, `:1407-1413`) | **N/A (no tile surface)** | Presets are a segmented control / dropdown, not tiles — there is nothing to animate. CapCut's curve tiles are small curve-graph icons, also static (Part 6 §(g)). No fix. |
| 29 | Background Blur / Colour / Image | `clip-inspector.slint:1233-1300` (Blur = four level **buttons** 0.0625/0.375/0.75/1 + None; Colour = `ColourField`; Image = a still from the bin) | **N/A (no tile surface)** | Buttons and a colour field, not preview tiles. CapCut's 218 pattern tiles are not copied (deliberate, stated in the code). No fix. |
| 30 | Effect chain rows (inspector / audio processor rows) | `ui/demo/effects-panel.slint` `EffectData` (imported by `editor.slint:4`, `config-pane.slint:12`); audio `ProcessorRows` | **FROZEN (static rows)** | Rows listing applied effects with params — no `Timer`, no thumbnail. They are a chain editor, not a browser; the preview for an applied effect is the monitor itself. Not a backlog item. |
| 31 | Drag-image chip (the ghost under the cursor while dragging) | `Payload.preview(...)` used by `CatalogueCard`, `MediaCard`, `PresetCard`, `ShapeCard`, `SoundRow`, `TransitionCard` | **N/A** | A transient static drag ghost. Not a preview surface. |

### 1f. Source stills — NOT-APPLICABLE (list, as required)

These are the pictures the cards are *drawn from*, not animation surfaces.
Listing them as FROZEN would be a category error.

| Still | File | Used by |
|---|---|---|
| Card still (effects/filters source) | `src/crates/concat-host/assets/card-still.jpg` (720×720; user in green kurta — part 1 swapped the girl out) | Every effect/filter card, `cards.rs:47` `STILL`, `MOMENT 0.9 s` |
| Transition still (cut source) | `src/crates/concat-host/assets/transition-still.jpg` (two men, brick wall) | Every transition still + its `turned()` mirror/hue-turned copy, `cards.rs:52` |
| Title still (text-effect source) | `src/crates/concat-host/assets/title-still.jpg` (girl, maroon hoodie, peace sign) | Text-effect cards (`Drawing::Title`), `cards.rs:56` |
| Captions still (Captions pickers' picture) | `src/crates/concat/ui/assets/captions-still.jpg` | `MotionPicker picture:` in the Captions page pickers, `media-pane.slint:2110` |
| Motion still (MotionCard fallback) | `src/crates/concat/ui/assets/motion-still.jpg` (192×192) | `MotionCard` fallback when no clip thumbnail, `motion-picker.slint` |
| Runtime stills in app data | `<app-data>/cards/still.jpg`, `transition-still.jpg`, `title-still.jpg` (written by `still_in` / `transition_still_in` / `title_still_in`, `cards.rs:700-706`) | Decoder source for the card painter; the `title-still-check.jpg` test artefact |
| Checkerboard ground | `src/crates/concat/ui/assets/checker.png` | Transparent-card ground |

Note: there is **no** `captions-still.jpg` in `concat-host/assets/` — the
Captions pickers' still lives in `ui/assets/` alongside `motion-still.jpg`.
`EDITION` is now 4 (`cards.rs:51`).

## 2. Counts

Counting one row per user-visible surface in §1 (rows 1–31, excluding the
source-still table §1f and the dead-code row #6, which has no live surface):

| Verdict | Count | Rows |
|---|---|---|
| **PLAYS** | **10** | #1, #2, #3, #4, #5, #7 (626/646 presets), #17, #18, #20, #21 |
| **PLAYS (conditional)** | **1** | #9 — desktop transitions; plays only after a local card round has drawn the 12 frames (fresh install / software-only adapter = stills until then) |
| **FROZEN** | **16** | #8, #10, #11, #12, #13, #14, #15, #16, #19, #22, #23, #24, #25, #26, #27, #30 |
| **NOT-APPLICABLE** | **4** | #28, #29, #31, plus #6 (dead `TextMotionCard`) and the §1f source stills |

Check: 10 + 1 + 16 + 4 = 31 rows. Of the 16 FROZEN rows, 4 are frozen **by
design** and are not backlog items (#19 filmstrip, #23 shape cards, #27 mask
tiles, #30 chain rows), and 2 are covered elsewhere (#12's card side is fixed
by #11's multi-moment work; #16's card side is correct as-is — its preview is
the monitor). That leaves the 10-row backlog in §3 (plus the 20 still presets
in #7's tail).

## 3. FROZEN list, prioritised — the part-2 implementation backlog

Biggest user-visible first. Each item names the fix and the files it touches.

1. **Phone transition shelf is stills** (#10) — the single biggest gap: the
   phone is the other half of the app and its transitions page shows the old
   frozen grid while the desktop plays. Fix: swap `ShelfGrid` for
   `TransitionShelf` in `ui/phone/editor.slint:1504-1522`. No Rust needed
   (`TransitionFrames` is app-wide). Smallest step in the whole backlog.
2. **Desktop transitions' cold-start window** (#9) — plays, but a fresh
   install (or a software-only adapter) shows stills until the first card
   round finishes, and the round is skipped entirely on software adapters
   unless `CONCAT_REQUIRE_GPU` is set (`cards.rs:560-575`). Fix options:
   bundle the 12 frames per transition (31 × 12 JPGs — the bundle grows, but
   the shelf plays on first launch), or draw frames eagerly at first launch
   with a progress state, or at minimum show a "drawing previews" state
   instead of silent stills. Needs a size/UX decision first.
3. **Effect / filter / LUT shelf cards are single stills** (#11) — the
   largest surface by count (133 bundled cards). Fix: multi-moment cards for
   the time-based family only (the 8 `[card]`-moment packages + the
   name-evident beat/pulse/glitch/shimmer/flicker set), reusing the
   transition-frames mechanism — render N moments in `cards.rs`, cycle on a
   33 ms timer in `CatalogueCard`. Still needed first: a shader-level count
   of which packages actually vary with time (31 WGSL files mention
   `moment`/`time`, many only in comments). Static looks/grades stay stills.
4. **Template rows have no imagery at all** (#24) — a first-class page that
   is pure text. Fix: a rendered thumbnail per template (first slot's frame)
   as a still first; animated only if the template's own frames are rendered.
   The most visible frozen page after #1.
5. **Footage preset rows are text-only** (#8) — fix by giving the preset
   rows a `PresetCard`-style animated sample (the enter/exit/loop data is
   already in `panes/footage_presets.rs`); or a `MotionCard` with the
   preset's enter tile.
6. **Voice rows have no voice preview** (#25) — fix: per-row play button
   speaking a sample line through the TTS path; gated on `voices-ready`.
7. **Audio-effect shelf has no audio preview** (#13) — fix: in-row play
   like `SoundRow`, previewing the voice change; needs a preview path for a
   chain effect, which does not exist today.
8. **`concat.caption-reveal` has no card** (#15) — fix: synthetic reveal
   map in `cards.rs` `Card::of` (prep-map §8 step 2). One package, one fix.
9. **StylePicker dropdown rows are stills** (#26) — fix: reuse the
   `PresetCard` timer in `PresetSwatch`, or accept (the shelf is the browsing
   surface). Lowest priority among the real gaps.
10. **Sticker tiles are static PNGs** (#22) — fix only if an animated
    sticker asset exists; none does today. Do not invent motion for a static
    graphic. Re-check against the installed app only if the user reports an
    animated sticker there.
11. **20 text presets with no entrance or loop** (#7, tail) — fix in data:
    give those 20 preset files an `enter` (or `cycle`) in their
    `preset.toml`; no code change. (Counted under PLAYS above; listed here
    so the 20 do not get lost.)

Deliberately **not** backlog: timeline filmstrip (#19), shape cards (#23),
mask tiles (#27), chain rows (#30) — frozen by design; speed-curve presets
(#28), background controls (#29), drag ghost (#31) — no tile surface;
bin-card stills (#16) and audition cards (#12) — their preview is the monitor,
which plays.

## 4. What CANNOT be verified on this VM

- **No GUI run, no installed exe here.** This Linux VM cannot run the built
  Cupcat app, let alone the installed Windows exe. Every PLAYS verdict above
  is a **code-path verdict**: a `Timer` with a stated interval, a frame list
  with a stated length and source, a call path (`preview_from` → `seek` +
  `play_toggle`) that reuses the normal transport. No verdict here is a
  witnessed playback.
- **The installed-app behaviour needs a manual pass in the built exe:**
  hover a MotionCard, a TransitionCard, a CaptionAnimRow and a PresetCard and
  watch them move; click a tile and watch the monitor seek + play; open the
  app fresh and check whether the transitions shelf plays before the first
  card round finishes (row #9's cold-start window); check the phone
  transitions sheet after the #1 fix.
- **Frame files on disk were not observed** — `transition_frames.rs` reads
  from the app-data cards dir, which does not exist on this VM (no run has
  drawn cards here). The claim "frames exist only after a local card round"
  rests on the code (`transition_frames.rs` header, `draw_all` drawing
  frames in-round, zero `-fNN` files in the 133-file bundle) plus the
  `transition_frames_span_the_cut` test — not on a directory listing of a
  machine that has run.
- **CapCut's installed-app tiles were not observed either** — the study is
  web-editor only (Parts 5–7), and hover-to-animate was never tested there.
  If the installed app's tiles turn out to be stills too, the backlog in §3
  is still the right work (the user ordered playing previews), but the
  "CapCut parity" framing for rows #11/#22 would need revisiting.
- **Counts that rest on code, not on running:** 646 preset dirs / 626 with
  an entrance or loop (counted from `preset.toml` files); 31/31 transition
  stills bundled; 133 bundled cards; 8 explicit `[card]` moments. The
  time-based effect family still needs the shader-level count (§3 item 3).
