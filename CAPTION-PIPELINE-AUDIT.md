# Cupcat Caption Pipeline — Code Audit

- **Repo:** `~/workspace/concat`, branch `cupcat-rename-anim`, HEAD `80c38311`
- **Date:** 2026-11-29
- **Scope:** read-only audit, no code changed. All line numbers are from this HEAD.
- **Verdict in one line:** the caption *generation → lane → reveal* chain is real and works, but there is **no per-word highlight clock at all** — the only per-word runtime behaviour is words appearing (alpha 0→1) in reading order — and **most of the 110 library names promise visuals the renderer cannot draw** (glow, karaoke fill, pill box, underline, spotlight, per-word scale). The names are labels on the only three knobs that exist: whole-clip enter, whole-clip exit, whole-clip loop, plus the reveal on/off flag.

---

## 0. Map of the pipeline

```
whisper (concat-speech) ──Segment + WordTiming──▶ CaptionsPane::Finished
        (transcribe.rs)                              (panes/captions.rs)
                                   ──Cue { words, word_timings }──▶
                                   place_captions()  (concat-host/src/captions.rs)
                                   ──Command::PlaceCaptions──▶
                                   Ed::place_captions (concat-doc/src/commands/project.rs)
                                     ├─ new lane, Lane.captions = CaptionLook
                                     ├─ one ordinary Title item per cue, item.picture.motion = look.motion
                                     └─ if look.reveal: one concat.caption-reveal Effect per item,
                                        progress keyed on word starts (timed) or evenly (untimed)
                                   ──▶ titles.rs: title baked ONCE to a static PNG + RevealMap
                                   ──▶ flatten.rs: motion → engine Motion; links() → AppliedFilter
                                   ──▶ compositor (preview + export share concat-export passes_at):
                                        per frame: Motion.pose_at(local) for the whole clip,
                                        shader_passes_at(at=fraction) → progress → WGSL gates
                                        alpha by reveal_order(uv) <= progress
```

Key structural fact: **a caption is an ordinary `Title` item on a lane whose `Lane.captions: Option<CaptionLook>` marks it as a caption lane** (`concat-doc/src/model/sequence.rs:156`, `concat-doc/src/model/look.rs:110-124`). "Whatever draws a title draws a caption" (`look.rs:107-109`). There is no caption-specific renderer, no caption-specific clip type, and no per-word item — one cue = one title clip holding the whole line as a single string.

---

## 1. Generation — whisper token timestamps and where per-word timings live

### 1.1 The transcription path

- Entry: `CaptionsPane::run_sound` — `src/crates/concat/src/panes/captions.rs:584`. Builds a `TranscribeRequest` (file path, audio stream, source start, window, model, language) and spawns it on a worker (`spawn_long_in_project`, out-of-process via `concat_speech::apart::transcribe` unless `CONCAT_TRANSCRIBE_IN_PROCESS` is set).
- Completion: `CaptionsMsg::Finished` — `captions.rs` (~`Finished` arm, lines ~285-340). Each `Segment` becomes a `Cue`:
  - `start` = clip timeline start + `segment.start / speed`, `len` = `(segment.end - segment.start) / speed`, min 0.2 s.
  - `word_timings` = segment words mapped to `WordTiming { text, start: word.start / speed, end: word.end / speed }` — i.e. **seconds from the cue's start, speed already divided out** (`concat-doc/src/commands/mod.rs:212-221` doc comment says exactly this).
- `Cue` / `WordTiming` definitions: `src/crates/concat-doc/src/commands/mod.rs:194-221`. `word_timings: Vec<WordTiming>` is documented as "empty where the cue was typed, imported, or heard without usable per-word times".

### 1.2 Whisper token timestamps — real, and explicitly enabled

- `src/crates/concat-speech/src/transcribe.rs:1255-1258`: `params.set_token_timestamps(true)` with the comment "Off by default in whisper-rs; without it the tokens report no times and the reveal falls back to its even split."
- `word_timings()` — `transcribe.rs:1399-1445`: iterates `segment.get_token(i)`, reads `token.token_data()` (`t0`/`t1` in centiseconds), skips special tokens (`id >= eot`), **returns empty if any token has a missing/backwards time** (`t0 < 0 || t1 < t0`), and returns empty if all times are 0 (untimed tokens).
- `group_word_tokens()` — `transcribe.rs:1449-1466`: groups token pieces into words — a piece starting with a space starts a new word, the rest join the previous word ("Hello", " world", "!" → words). Returns `None` on any bad time.
- `keep_segment()` — `transcribe.rs:1361-1382`: **keeps word timings only if their count exactly equals the word count of the (possibly unlooped/pruned) text**; otherwise drops them entirely (`words: Vec::new()`). Same guard exists in `concat-host/src/captions.rs:62-101` (`heard_cues`): timings not one-per-word are left out, "never keyed against other words".
- `Segment.words` — `transcribe.rs:850-886`: `pub words: Vec<WordTiming>`, `#[serde(default)]` — old files without timings read back with none and fall back to even split.

### 1.3 Where per-word timings live — and where they DIE

This is the most important structural finding in §1:

- **Timings live only transiently in `Cue.word_timings`** (the command payload). They are consumed exactly once, at placement, by `timed_starts()` (`concat-doc/src/commands/project.rs:79-95`) to build the reveal keyframes, and then **discarded**.
- **Nothing in the document model stores per-word timings.** `grep word_timings src/crates/concat-doc/src/model/ src/crates/concat-doc/src/file/` returns nothing. A placed caption item (`Item` + `Title`) has no timing field; `Title.runs` (`look.rs:159`) holds only *styling* (color/weight/scale), never times.
- The code says so itself — `project.rs:48-54` (`reveal_keys_timed` doc): "A cue with no timings gets `reveal_keys` instead, and **a restyle re-keys evenly too, because a placed caption keeps no word timings**." And `project.rs:321-341` / `352-372` (`set_caption_look`): on restyle, an existing reveal effect is **re-keyed evenly** across the caption; fresh ones get `reveal_effect` (even), never timed.
- **Consequence:** speech-synced reveal exists only for the *first* placement of a whisper-generated caption. Any later restyle (library pick, preset pick, reveal toggle, lane restyle) silently converts it to an even split. There is no way to recover the timings afterwards short of re-transcribing.

### 1.4 The other two generation paths (no timings by construction)

- **Script:** `run_script`, `captions.rs:545-583`. `script_captions()` (`captions.rs:1974`) splits text into sentences, wraps at `CAPTION_CHARS = 42` (`captions.rs:1966`), durations = `chars / CHARS_PER_SECOND (14.0)` clamped to 1–7 s. `word_timings: Vec::new()` with the comment "A typed script was never heard, so it carries no timings and its reveal keys evenly."
- **SRT import:** `import_srt` / `srt_commands`, `captions.rs:355+` and `~810-830`. Same: `word_timings: Vec::new()`, "An imported file carries no word timings, so its reveal keys evenly."
- Placement constants: `concat-host/src/captions.rs:19-23` — offsets `[0.35, 0.0, -0.35]` (bottom/centre/top, frame-height fraction from centre), sizes `[0.04, 0.05, 0.065]`. Shortest caption 0.2 s (`SHORTEST`, `captions.rs:26` host file; `MIN_LEN` floor in `project.rs`).

---

## 2. Caption lanes and `CaptionLook`

### 2.1 Lanes

- `caption_lanes(doc)` — `panes/captions.rs:175-180`: lanes whose `Lane.captions.is_some()`.
- `is_caption(doc, id)` — `captions.rs:183-189`: a `Kind::Text` item on such a lane.
- `place_captions` (host) — `concat-host/src/captions.rs:140-164`: filters empty cues, returns a single `Command::PlaceCaptions { lane: None, look, cues }` — **one edit, one new lane, one look**.
- `Ed::place_captions` — `concat-doc/src/commands/project.rs:219-297`: creates a new lane at `Stack::Top` (or reuses the named lane's held look), stores a tidied copy of the look on the lane (`tidy_look`, `project.rs:18-27`: clears content/runs, clamps `offset_y` to ±2.0), sorts cues by start, clips each cue at the next cue's start, finds a free gap, and inserts one `Item` per cue: `Content::Title(look.title_for(cue.words, Vec::new()))`, `item.picture.offset_y = look.offset_y`, `item.picture.motion = look.motion.clone()`. **Note the empty runs: `Vec::new()` — placed captions never carry per-word styling.**
- `SetCaptionLook` — `project.rs:299-380`: updates the lane look and rewrites **every** title on the lane (style, `offset_y`, `motion`), adds a reveal effect where missing, re-keys existing ones evenly, or strips the effect when `reveal` is false.
- Lane discovery for UI/restyle: `caption_lane_looks(studio)` — `captions.rs:1926-1939`; `restyle_caption_lanes_to_preset` — `captions.rs:1942-1964` (preset style + animation + reveal onto every lane, keeping each lane's place).

### 2.2 `CaptionLook` — the whole of what a lane remembers

`src/crates/concat-doc/src/model/look.rs:110-124`:

```rust
pub struct CaptionLook {
    pub title: Title,      // the look as a title holds it; no words, no runs of its own
    pub offset_y: f64,     // down from centred, share of frame height
    pub motion: Motion,    // doc Motion: enter / exit / repeat — empty is still
    pub reveal: bool,      // word-by-word reveal via concat.caption-reveal, keyed evenly
}
```

That is the entire caption state. There is no glow, no highlight colour, no active-word style, no per-word transform, no blur, no gradient — because `Title` itself (`look.rs:17-67`) has only: font family/size/weight, italic/underline/strikethrough, one fill `color`, `opacity`, align, case, line height, tracking, max width/height, stroke colour/width, a boolean `shadow`, an optional plate colour + padding/radius, and `runs: Vec<TextRun>`. `TextRun` (`look.rs:159-178`) adds per-range color / font_scale / weight / italic / underline / strikethrough / stroke_color — **styling only, no timing, no animation**.

### 2.3 Where `CaptionLook.motion` is consumed at render/playback

- Doc `Motion` — `concat-doc/src/model/item.rs:472-503`: `enter: Option<Move{name, len}>`, `exit: Option<Move>`, `repeat: Option<Loop{name, lap, amount}>`. Names are strings; "A move's name this build does not know is kept and does nothing" (`item.rs:468-471`).
- Flatten: `concat-export/src/flatten.rs:542-562` (`motion()`): parses each name via `EngineMove::parse` / `Cycle::parse`; **an unknown name is silently dropped** (`and_then`, `?` inside the closure). `flatten.rs:213` wires `motion: motion(&item.picture.motion)` into the engine clip.
- Engine: `concat-core/src/motion.rs:319-352` (`Motion::pose_at(local, length)`): pure function of clip-local time — enter occupies the first `enter` seconds, exit the last `exit` seconds (if they overlap on a short clip they share it proportionally via `fit`), cycle runs throughout. `concat-core/src/timeline.rs:307-313` (`Clip::pose_at`) and `293-303`/`331-340` (`transform_at`, `opacity_at`) apply the resulting `Pose` (dx, dy, scale, rotation, opacity, stretch_x/y) to the **whole clip**.
- Titles specifically: `concat-host/src/titles.rs:440-490` — a title is painted to a frame-sized PNG and rejoins the flattened list as an image clip carrying the clip's timing/transform/opacity; `titles.rs:460-470` forces `stretch_x = stretch_y = 1.0` for titles ("its glyphs keep their shape"). So motion moves the baked picture as a card; it never touches the glyphs.

---

## 3. Per-word highlight during playback — DOES IT EXIST? No.

### 3.1 What actually happens per frame while the video plays

There are exactly two per-frame, time-driven mechanisms for a caption, and neither is a per-word highlight:

1. **Whole-clip motion** (§2.3): `Motion.pose_at(local_time)` → one `Pose` for the entire caption picture. It does not know words exist.
2. **Reveal progress** (§5): the `concat.caption-reveal` effect's `progress` knob is evaluated at the clip fraction for the current frame — `concat-export/src/lib.rs:2832-2846` (`passes_at`: `at = clip.fraction_at(time)`), `concat-effects/src/catalogue.rs:1220-1230` (`shader_passes_at`), `concat-effects/src/applied.rs:52-71` (`params_at`: keyframe track interpolation via `Track::value_at`). The WGSL (`concat-effects/packages/concat.caption-reveal/effect.wgsl`) then does one comparison per pixel: `reveal_order(uv) <= progress ? show : alpha 0`. Preview and export share this path (`concat-export` `passes_at` is called for both the monitor compositor and the export compositor; `concat-host/src/preview.rs` builds its frames through `concat_export::PreviewPlan` / the same `FramePlan` machinery).

So yes, there IS a live per-frame clock driving the reveal — **but it is a clock over a single scalar (`progress` 0→1), not a per-word clock**. It can only say "the first N% of words (in reading order) are visible". It cannot say "word 3 is active now".

### 3.2 What does NOT exist (searched, not found)

- **No "active word" concept anywhere.** `grep -ri "active.*word|current_word" src/crates/concat-host/src/ src/crates/concat/src/` finds only the library *names* "Scale Active Word" / "Glow Active Word" (`panes/captions.rs:1712,1720`) and `monitor.rs:136` (`flat.highlighted = true`, which is the *selection outline* on the monitor, not a word). No code anywhere computes "which word is under the playhead".
- **No per-word clock.** Nothing at playback reads `WordTiming` — the timings are gone by then (§1.3). The reveal keys are the only surviving trace, and they are baked into `Effect.params` as `Key<f64>` values at placement time.
- **No runtime mutation of `Title.runs`.** Titles are baked once to pixels in `concat-host/src/titles.rs` (`painted_live`, cache keyed by style/size/fonts; "What a title does *not* key on is where it sits or when it plays", `titles.rs:13-17`). A run that changed colour/scale per word at playback would require re-painting the title every frame; the architecture paints once and then only transforms the finished picture. The `RevealMap` (`concat-core/src/shader.rs:220-290`, baked by `titles.rs:1002-1010` `reveal_of` from `concat_text::WordRect`s) is the *only* per-word data that survives to the GPU — and it encodes **order only** (one byte per pixel: `index/last * 255`), not identity, colour, or timing.
- **Highlight as CapCut means it (current word bigger / different colour / pill background / underline sweep) is therefore impossible in the current pipeline**, not merely unimplemented: the painter receives one static `TitleStyle` (`titles.rs:1017-1070`), the shader receives one static picture + one order map, and the only animated inputs are the whole-clip `Pose` and the scalar `progress`.

### 3.3 What the user actually sees during playback

- `reveal=false`: the whole caption line is visible for its full duration, doing only its enter/exit/loop whole-clip motion.
- `reveal=true`: words pop into visibility one by one (hard on/off per word, no fade/scale per word — the WGSL is a binary alpha gate), at the keyed times: speech-synced only if placed fresh from whisper (§1.3), otherwise evenly spaced across the caption. Once a word is shown it stays shown in the *same* style as every other word; there is no "current word" emphasis, no de-highlight of past words, no karaoke fill sweep.

---

## 4. The 110-entry `CAPTION_ANIMATIONS` library — do they all play?

Source: `src/crates/concat/src/panes/captions.rs:998-1905` (`CaptionAnimationEntry { name, family, enter: Option<MoveKind>, exit: Option<MoveKind>, repeat: Option<CycleKind>, reveal: bool }`, `CAPTION_ANIMATIONS` at `:1011`).

### 4.1 Inventory (counted from the source, not the header comment)

| Family | Count | reveal=true |
|---|---|---|
| Glow | 6 | 0 |
| Word by Word | 6 | 6 |
| Flow | 6 | 0 |
| Glitch | 6 | 1 (Broken Signal) |
| Premium | 6 | 3 (Grand Entrance, Cinematic Fade, Golden Hour) |
| Pop | 5 | 0 |
| Bounce | 5 | 0 |
| Slide | 5 | 0 |
| Zoom | 5 | 0 |
| Spin | 3 | 0 |
| Fade | 3 | 1 (Gentle Fade) |
| Viral Pop & Bounce | 12 | 0 |
| Kinetic & Smooth | 12 | 2 (Mask Reveal, Tracking Expand) |
| Karaoke & Highlight | 8 | 8 |
| 3D & Flip | 7 | 0 |
| Glitch & FX | 8 | 0 |
| Cinematic & Reveal | 7 | 3 (Typewriter Cursor, Letter Stagger Wave, Outline Fill Reveal) |
| **Total** | **110** | **24** |

Original 56 = Glow…Fade (6+6+6+6+6+5+5+5+5+3+3 = 56). Newer 54 = Viral Pop & Bounce 12 + Kinetic & Smooth 12 + Karaoke & Highlight 8 + 3D & Flip 7 + Glitch & FX 8 + Cinematic & Reveal 7 = 54. Counts check out.

### 4.2 How a pick lands — the funnel that flattens everything

- UI: library is pushed to Slint once (`src/crates/concat/src/lib.rs:689-728`), each entry reduced to `{name, family, enter/exit/cycle as picker indices (-1 for none), reveal}`.
- Pick: `Studio::apply_caption_animation(index)` — `src/crates/concat/src/studio/inspector.rs:541-570`: looks the entry up, calls `animation_motion(entry)` (`captions.rs:1907-1925`), and writes **only** `look.motion` + `look.reveal` onto every caption lane via `SetCaptionLook`. Style, place and words are untouched (doc comment at `inspector.rs:538-540`).
- `animation_motion` hard-codes the only durations that exist: **enter 0.5 s, exit 0.5 s, loop lap 1.0 s at amount 1.0** (`captions.rs:1907-1925`). Every one of the 110 entries therefore plays with identical timing; only the *choice* of move/loop differs.
- The same funnel applies to the "Animations" tab's individual motion pickers (`set_caption_motion`, `inspector.rs:485-516`) and the reveal switch (`set_caption_reveal`, `inspector.rs:518-537`).

### 4.3 Verdict per family — all 110 "play", none is a silent no-op, but most names over-promise

Verified mechanically: **no entry has enter=None + exit=None + repeat=None** (so none is literally empty), and **no two entries share the same (enter, exit, repeat, reveal) tuple** (the header comment's uniqueness claim holds). All move/loop names come from `Move::ALL` (14) / `Cycle::ALL` (9), so `flatten.rs:542-562` `parse()` always succeeds — there is no unknown-name drop for library entries.

So in the narrow sense — "does picking it change something visible" — **all 110 play**. But the honest audit is in the second column: what the name promises vs. what the funnel can deliver (enter/exit/loop whole-clip transform + optional reveal gating). Sample checks:

- **Glow (6)** — "Neon Glow", "Glow Pop", "Neon Rise", "Glow Flicker", "Soft Glow", "Glow Spin": **the glow is fake.** There is no glow anywhere in the caption path. `Title` has no glow field (`look.rs:17-67`); `TitleStyle` in `concat-text` (`src/crates/concat-text/src/lib.rs:82-139`) has no glow field either — only a boolean `shadow` (a fixed black, offset, blurred drop shadow, `lib.rs:1784-1917`). A shape's `ShapeShadow` (`look.rs:315-324`) can be a glow ("a shadow or a glow when it has no distance") but that is for *shapes*, and `title_style()` (`titles.rs:1017`) never maps anything to it. The one real neon look is the *preset* `concat.neon-glow` (`text-presets/concat.neon-glow/preset.toml`: cyan `#00f0ff` fill + dark stroke + breathe loop) — i.e. a colour choice, not a glow effect. The six library entries differ only in enter/loop (Fade+Pulse, Pop+Pulse, Rise+Breathe, Fade+Flicker, Fade+Breathe, Spin+Pulse); pick "Neon Glow" vs "Soft Glow" and the only on-screen difference is Pulse (scale swell) vs Breathe (opacity dip).
- **Word by Word (6)** — all `reveal=true`, all real: words appear in sequence. But the per-word *entrance* the names imply (Word Pop = each word pops, Word Bounce = each word bounces) does **not** happen: the enter move applies to the whole line once, and the reveal only gates alpha. "Word Pop" = whole line pops in once + words appear one by one. The pop is not per word.
- **Flow (6)** — real, but only as whole-clip loops (Float/Sway/Breathe at 1 s laps). "Gentle Float" vs "Cloud Drift" differ only in loop + exit.
- **Glitch (6) / Glitch & FX (8)** — real only as `Jitter`/`Flicker` cycles (small whole-clip dx/dy/rotation steps, opacity dips) — `motion.rs:Cycle::pose`, Jitter/Flicker arms. "RGB Glitch Split", "Chromatic Pulse", "Camera Shake", "Static Jitter" promise channel-split / chromatic / shake visuals; the renderer has no channel split, no chromatic aberration on titles, and "shake" is just the same Jitter primitive. "RGB Glitch Split" is literally enter=Swing + repeat=Jitter — identical in kind to any other Jitter entry.
- **Premium (6)** — label only; the code says so ("a label only — no paywall, no gating", `captions.rs` Premium comment). "Spotlight", "Grand Entrance", "Golden Hour" etc. are ordinary enter/exit/loop combos; there is no spotlight, no golden-hour grade, nothing premium in the render.
- **Karaoke & Highlight (8)** — the most misleading family. All 8 are `reveal=true`, so words do appear sequentially — but **none of the named highlight mechanics exists**: "Karaoke Word Fill" (no fill sweep — the WGSL gates alpha, it cannot fill a word with a second colour), "Active Pill Box" (no pill — a plate is a static rectangle behind the *whole* title, `Title.plate`, not per word and not animated), "Highlighter Sweep" (no sweep), "Color Flip Pop" (no colour flip — `progress` carries no colour; `TextRun.color` is static and never animated), "Underline Draw" (no underline animation — underline is a static boolean), "Word Spotlight" (no spotlight), "Scale Active Word" (no per-word scale — `Pose.scale` scales the whole baked picture), "Glow Active Word" (no glow, see above). What the user gets from all eight is: words appearing one by one + one whole-clip enter/exit/loop. "Color Flip Pop" vs "Word Spotlight" differ only in that one has enter=Pop+Pulse and the other ZoomIn+Pulse.
- **3D & Flip (7)** — "3D" is a misnomer: `Flip` is `stretch_x = cos(...)` (`motion.rs:Flip` arm) — a 2D squash that *suggests* a card flip; there is no perspective/3D transform in `Pose` (no perspective, no rotateX/Y). "Cube Rotate" is enter=Spin + exit=Spin (flat 2D rotation). Plays, but not 3D.
- **Kinetic & Smooth (12)** — "Soft Focus In" implies blur/focus pull; there is no focus/blur primitive (see §7). It is enter=ZoomIn + exit=Fade. "Mask Reveal" / "Tracking Expand" are `reveal=true` with ordinary enters; there is no mask and tracking (letter-spacing) is a static `Title.tracking`, never animated.
- **Cinematic & Reveal (7)** — "Typewriter Cursor": no cursor glyph exists; it is Fade + reveal. "Letter Stagger Wave": letters do not stagger — reveal works per *word* (RevealMap is built from `WordRect`s), never per letter/character. "Outline Fill Reveal": no fill animation; outline is a static stroke.
- **Pop / Bounce / Slide / Zoom / Spin / Fade** — these are honest: the names describe exactly the `Move` they use, and they play as named (whole-clip).

### 4.4 Timing caveats that make some entries *nearly* invisible

- **Short captions swallow the motion.** `Motion::pose_at` (`motion.rs:319-352`): enter 0.5 s + exit 0.5 s on a caption shorter than 1 s are compressed by the `fit` factor (e.g. a 0.4 s caption gives each 0.2 s). Whisper segments are often 0.5–2 s, so the library's fixed 0.5 s enter/exit are frequently compressed to a flicker, and the 1.0 s loop lap never completes a full lap on a sub-second caption (Pulse/Breathe/Float show only their first fraction). This is not a no-op, but on typical caption lengths the loop half of many entries is barely perceptible.
- **Restyle loses speech sync** (§1.3): every library pick goes through `SetCaptionLook`, which re-keys reveal evenly. So a "Word by Word" / "Karaoke" pick on whisper captions *removes* the speech timing it was presumably chosen to exploit.

---

## 5. What `reveal=true` does at runtime, exactly

### 5.1 The mechanism, step by step

1. **Placement** (`project.rs:219-297`): if `look.reveal`, each caption item gets one `Effect { package: "concat.caption-reveal", params: { progress: keys } }` appended to `item.effects`.
   - With whisper timings: `reveal_effect_timed` (`project.rs:111-124`) + `reveal_keys_timed` (`project.rs:55-77`): keys at `0.0` at tick 0, then `i/n` at the *i-th word's start* (word `start`s from `timed_starts`, `project.rs:79-95`, clamped into the caption, sorted), then `1.0` at the last tick. Linear easing. Note: keys use word **starts only** — the word *ends* are never used, and the last word's key is the caption end, so the final word appears at its start and the progress sits at 1.0 for the rest of the caption.
   - Without timings (script / SRT / restyle / mismatched counts): `reveal_effect` (`project.rs:97-109`) + `reveal_keys` (`project.rs:39-45`): exactly two keys, `0.0` at first tick, `1.0` at last tick — a perfectly even ramp.
2. **Baking** (`titles.rs:1002-1010`, `concat-core/src/shader.rs:220-290`): the title's layout yields `WordRect`s in reading order; `RevealMap::from_rects` writes `index/(n-1) * 255` into every pixel of that word's box (0 outside all words = "already revealed"). The map is fixed for the clip's life.
3. **Per frame** (`lib.rs:2832-2846` `passes_at` → `catalogue.rs:1220` `shader_passes_at` → `applied.rs:52` `params_at`): `progress` = keyframe-interpolated value at the clip fraction (`flatten.rs:376-378` `share_of` converts Tick keys to 0..1 shares; `flatten.rs:491-526` `links`/`link_of`).
4. **Shader** (`concat-effects/packages/concat.caption-reveal/effect.wgsl` + `effect.toml`): `shown = reveal_order(uv) <= progress ? 1 : 0; colour.a *= shown`. Binary per-word visibility. The package's own doc is explicit: "this is visibility gating and nothing more: no word scales, pops or moves here".
5. **Toggle/restyle** (`project.rs:299-380`): turning reveal on adds the effect (even keys); turning it off removes it (`item.effects.retain(...)`); re-keying on restyle is always even.

### 5.2 Which presets / entries carry it

- **Library entries:** 24 of 110 (§4.1 table) — all 6 Word by Word, all 8 Karaoke & Highlight, plus Broken Signal, Grand Entrance, Cinematic Fade, Golden Hour, Gentle Fade, Mask Reveal, Tracking Expand, Typewriter Cursor, Letter Stagger Wave, Outline Fill Reveal.
- **Text presets (caption styles):** `reveal = true` is a per-preset TOML key (`src/crates/concat/src/presets.rs:99-102`, parsed at `:775-797`; consumed by `caption_base`, `captions.rs:954-983` — `preset.reveal` becomes the look's reveal for the *next* generation, and `restyle_caption_lanes_to_preset` for existing lanes). Of the 14 shipped caption styles (`presets.rs:579-601`), exactly **3** carry it: `concat.karaoke-pop`, `concat.highlight`, `concat.karaoke-highlight`. (Many `concat.cc-*` CapCut-parity presets also carry `reveal = true`, but those are not the 14 caption styles.) Default when no preset / "default" preset: `reveal = false` (`captions.rs:977-982`).

### 5.3 What changes on screen

With `reveal=true`, a caption starts empty and its words appear left-to-right, top-to-bottom, one at a time, each appearing whole (no per-word fade/scale/slide). With `reveal=false`, the full line is visible from its first frame. That is the *entire* on-screen difference. It does not change colour, size, position, background, or motion. (Edge case: a one-word caption with reveal shows nothing until `progress` reaches 0 — i.e. it is invisible at the very first frame and then appears; with timed keys the single word's start key is skipped by `skip(1)` in `reveal_keys_timed`, so a one-word timed caption is effectively a 0→1 ramp over its whole length.)

---

## 6. Inventory of motion primitives

### 6.1 `Move` — enter/exit primitives (`concat-core/src/motion.rs:21-177`)

14 entries, `Move::ALL` (`motion.rs:55-70`). Each is `pose(s)` with `s ∈ [-1, 1]` (-1 arriving, 0 at rest, 1 gone); all are at `Pose::REST` at `s = 0` (tested, `motion.rs` tests). A `Pose` has only `dx, dy, scale, rotation, opacity, stretch_x, stretch_y` (`motion.rs:355-373`).

| Move | What it does (`pose`) |
|---|---|
| `Fade` | opacity `1 - \|s\|` only |
| `SlideLeft` | `dx = -travel` (arrives from right, leaves to left); full frame width |
| `SlideRight` | `dx = +travel` |
| `SlideUp` | `dy = -travel` (arrives from below) |
| `SlideDown` | `dy = +travel` |
| `ZoomIn` | scale `2^(travel·1.2)`, opacity fades with distance |
| `ZoomOut` | scale `2^(-travel·1.2)`, same opacity fade |
| `Pop` | enter: `back_out` overshoot scale + fast opacity; exit: `back_in` wind-up shrink |
| `Drop` | enter: falls from above with `bounce_out`; exit: falls below under gravity (`dy = s²·1.2`) |
| `Rise` | `dy = -travel·0.12` (small float up) + opacity `1 - \|travel\|` |
| `Spin` | rotation `travel·360°`, scale/opacity collapse at the extremes |
| `Flip` | `stretch_x = cos(travel·π/2)` — horizontal squash suggesting a card turn; **not 3D** |
| `Swing` | enter: pendulum rotation `-40°·(1-p)²·cos(p·11)`; exit: drops off hinge (`rotation -35°·s²`, `dy = s³·1.3`) |
| `Squash` | enter: `elastic_out` stretch (`stretch_x` up to 2.4, `stretch_y` from 0); exit: widens + flattens |

Easing: enter decelerates (`ease_out`), exit accelerates (`ease_in`) — `motion.rs:100-113`.

### 6.2 `Cycle` — loop primitives (`concat-core/src/motion.rs:179-296`)

9 entries, `Cycle::ALL` (`motion.rs:202-212`). `pose(phase, amount)`; `phase` is laps (1.0 = one lap), `amount` 1.0 as designed.

| Cycle | What it does |
|---|---|
| `Pulse` | scale `1 + 0.06·a·(0.5-0.5·cos)` — gentle swell |
| `Heartbeat` | scale with two Gaussian beats per lap (at 0.10 and 0.28) |
| `Float` | `dy = -0.02·a·sin`, rotation `1.5°·a·sin` — bob + slight tilt |
| `Wiggle` | rotation `6°·a·sin(2·turn)` — fast rocking |
| `Sway` | rotation `4°·a·sin`, `dx = 0.012·a·sin` — slow lean |
| `Jitter` | deterministic hash-stepped `dx/dy/rotation` jumps (12 steps/lap) — twitch |
| `Spin` | rotation `360°·lap` — continuous flat rotation |
| `Flicker` | opacity dips to `1-0.6a` on ~35% of 10 steps/lap — failing-bulb |
| `Breathe` | opacity `1 - 0.35·a·(0.5-0.5·cos)` — slow fade in/out |

Note `Motion::pose_at` composes enter → exit → cycle with `Pose::then` (additive offsets, multiplicative scale/opacity/stretch).

### 6.3 Other primitives in the motion system (not in the caption library)

- **Keyframe animation** (`Item` keyed properties — `concat-doc` `Animated<T>` / `KeyProperty`): per-clip transform/opacity/property tracks, evaluated by `Clip::transform_at`/`opacity_at` (`timeline.rs:293-340`) *under* the motion pose. Captions can carry these (they are ordinary clips), but the caption UI/library never creates them for captions.
- **Effect parameters with keys** (`AppliedFilter.keys` → `Track::value_at`): the only per-frame animated scalar channel, used by `caption-reveal`'s `progress` and by effect knobs generally.
- **No other primitives exist**: no per-word, per-letter, per-run, blur, or colour animation primitives anywhere in `concat-core/src/motion.rs`, `concat-core/src/animate.rs`, or the doc model.

---

## 7. What the renderer CANNOT do today (with the code reason)

| # | Cannot do | Code reason |
|---|---|---|
| 1 | **Real blur on a caption** (blur-in, "Soft Focus In", background blur) | No blur field on `Title`/`TitleStyle` (`look.rs:17-67`; `concat-text/src/lib.rs:82-139`). The only blur in `concat-text` is internal: a fixed box blur used to render the drop shadow (`lib.rs:1319-1335`, `1784-1917`, radius `em·0.04`). `Pose` (`motion.rs:355`) has no blur channel, and no `Move`/`Cycle` touches blur. (Blur *effect packages* exist for video layers in `concat-effects`, but they operate on the layer picture, not on glyphs, and the caption UI never attaches them.) |
| 2 | **Text glow / neon glow** | No glow colour/radius/intensity field on `Title` or `TitleStyle`; the painter's only luminous-adjacent feature is the boolean black drop shadow. `ShapeShadow` can be a glow, but only for shapes (`look.rs:315-324`) and `title_style()` never maps it. The "Glow" family is therefore enter/exit/loop only (§4.3). |
| 3 | **Per-word independent transforms** (word pops, bounces, scales, slides as it is spoken) | Motion is a single `Pose` for the whole baked picture (`motion.rs:319`, `timeline.rs:307`). Titles are baked once to a static PNG (`titles.rs:13-17, 440-490`); glyphs cease to exist as separate objects. `RevealMap` carries order only (`shader.rs:220-290`). There is no per-word transform channel in the model, the flattener, or the shader. |
| 4 | **Karaoke fill / colour-sweep highlight** (word fills with a second colour as it is sung, active word in another colour) | The reveal WGSL is an alpha gate only (`effect.wgsl`: `c.a * shown`); it cannot recolour. `TextRun.color` is static per range and baked into the PNG; nothing animates runs at playback, and runs are never created per word at placement (`project.rs:270` passes `Vec::new()`). The `progress` scalar carries no colour. |
| 5 | **Per-word / active-word highlight of any kind** (pill, underline sweep, spotlight, scale, colour flip) | Same as 3+4, plus: no active-word computation exists (§3.2). The "Karaoke & Highlight" family names eight mechanics that have no corresponding code path; `apply_caption_animation` (`inspector.rs:541`) can only set motion+reveal. |
| 6 | **Gradient text** | `Title` has a single `color: Color` (+ per-run `color`); there is no gradient field. Gradient exists only on `ShapeStyle.gradient` (`look.rs:200-206`) and is painted by the *shape* painter (`concat-text/src/shape.rs:333-361`), never for text. `title_style()` (`titles.rs:1017-1070`) maps no gradient. |
| 7 | **Per-letter / per-character animation** (typewriter stagger, letter wave) | `RevealMap` is built from `WordRect`s (`titles.rs:1002-1010`; `concat-text/src/lib.rs:178-190` — "keys off this order rather than the word itself"). There is no `LetterRect`/char map, and the typewriter preset itself admits it: `text-presets/concat.typewriter/preset.toml` — "static by design: typewriter needs per-character reveal, which no motion expresses". |
| 8 | **True 3D transforms** (perspective flip, cube rotate, rotateX/Y) | `Pose` has one flat `rotation` (degrees, in-plane) and `stretch_x/y` only (`motion.rs:355-373`). `Flip` is `cos()` squash. No perspective matrix exists in the motion or compositor path for clips. |
| 9 | **Animated tracking / letter-spacing, animated stroke, animated plate** | `tracking`, `stroke_width`, `plate` are static `Title` fields, painted once; no keyframe channel is wired to them in the caption UI, and `Motion` cannot express them. |
| 10 | **Speech-synced reveal after any restyle** | Timings are not persisted (§1.3); `set_caption_look` re-keys evenly (`project.rs:352-372`). The only way back is re-transcription + fresh placement. |
| 11 | **A caption look that varies per caption on a lane** | By design: one `CaptionLook` per lane, applied to every title on it (`SetCaptionLook` rewrites all). A single caption can be hand-edited into a plain title, but then it stops following the lane (`is_caption` still true by lane, but its look diverges; restyle overwrites it). |
| 12 | **Slint-side caption animation preview** | Not a renderer limit but an architecture note: Slint only renders the *panels* (library list, pickers). Caption pixels are rendered by the GPU compositor (`concat-host/src/preview.rs`, `concat-export` frame plans). There is no lightweight "animate this caption in the panel" path — the Animations tab can only show the *current* lane look's motion fields and the library highlight (`keyframes.rs:2080-2100`), not a live per-entry preview. (Whether the tab currently shows even that is a UI question, out of scope for this code audit — but no code path exists that renders a library entry's motion without applying it to the lane first.) |

### 7.1 What DOES work (for balance)

- Whisper transcription with real token timestamps; speech-synced reveal keys on fresh placement.
- Even-split reveal for script/SRT/old/restyled captions — always works, never crashes on missing timings (every consumer has the empty fallback).
- Whole-clip enter/exit/loop motion for all 14 moves × 9 cycles, in preview and export through the same code (`flatten.rs:542`, `motion.rs:319`, `lib.rs:2832` `passes_at`).
- Lane model: one edit places many captions; one `SetCaptionLook` restyles all; undo is one step per pick (`inspector.rs:541-570`).
- Reveal gating itself is cheap and correct: baked order map + one scalar + one comparison; it cannot desync from the picture because both come from the same layout pass.

---

## 8. Broken / fake — consolidated list

1. **FAKE — "Glow" family (6 entries):** no glow exists in the caption renderer. Names are labels on Fade/Pop/Rise/Spin + Pulse/Breathe/Flicker.
2. **FAKE — "Karaoke & Highlight" family (8 entries):** no karaoke fill, pill, highlighter, colour flip, underline draw, spotlight, per-word scale, or per-word glow exists. All eight deliver "words appear one by one + whole-clip motion".
3. **FAKE — "3D & Flip" (7):** no 3D; Flip is a 2D `cos()` squash, "Cube Rotate" is flat Spin.
4. **FAKE — "RGB Glitch Split", "Chromatic Pulse", "Camera Shake", "Soft Focus In", "Mask Reveal", "Tracking Expand", "Letter Stagger Wave", "Outline Fill Reveal", "Typewriter Cursor":** each names a visual (channel split, chromatic, focus/blur, mask, tracking, per-letter, fill, cursor) that has no primitive; each resolves to an ordinary enter/exit/loop + optional reveal.
5. **FAKE — "Word Pop / Word Bounce / Word Zoom" etc.:** the pop/bounce/zoom is whole-line, once — not per word. The reveal only gates alpha per word.
6. **FAKE — "Premium" (6):** label only, by the code's own comment; nothing premium renders.
7. **BROKEN-BY-DESIGN — speech sync is single-use:** whisper timings are consumed at placement and discarded; any restyle (including picking any of the 110 animations) silently downgrades reveal to an even split. The UI gives no indication this happened.
8. **WEAK — fixed 0.5 s / 0.5 s / 1.0 s timing for all 110 entries** (`captions.rs:1907-1925`): on typical sub-second captions the enter/exit are compressed and the loop never completes a lap, so many entries are visually near-identical in practice despite distinct tuples.
9. **NOT BROKEN — all 110 entries do play** (no empty tuple, no unparsable name, no dropped motion in `flatten.rs`). The failure mode is over-promising names, not silent no-ops.
10. **NOT BROKEN — per-frame reveal clock is real:** `progress` is evaluated from the playhead every frame in preview and export; words genuinely appear in sequence while the video plays. What is missing is any *highlight* (emphasis on the current word), not any clock.

---

## 9. Files consulted (primary evidence)

- `src/crates/concat/src/panes/captions.rs` — sheet, generation, `CAPTION_ANIMATIONS` (:1011), `animation_motion` (:1907), `caption_base` (:954), `restyle_caption_lanes_to_preset` (:1942)
- `src/crates/concat-speech/src/transcribe.rs` — `set_token_timestamps` (:1258), `word_timings` (:1399), `group_word_tokens` (:1449), `keep_segment` (:1361), `Segment` (:850)
- `src/crates/concat-host/src/captions.rs` — `place_captions` (:140), `heard_cues` (:62), `caption_look` (:103)
- `src/crates/concat-doc/src/commands/project.rs` — `place_captions` (:219), `set_caption_look` (:299), `reveal_keys[_timed]` (:39/:55), `timed_starts` (:79), `CAPTION_REVEAL` (:30)
- `src/crates/concat-doc/src/commands/mod.rs` — `Cue` (:194), `WordTiming` (:212)
- `src/crates/concat-doc/src/model/look.rs` — `Title` (:17), `CaptionLook` (:110), `TextRun` (:159)
- `src/crates/concat-doc/src/model/item.rs` — doc `Motion`/`Move`/`Loop` (:472-503)
- `src/crates/concat-core/src/motion.rs` — engine `Move` (:21), `Cycle` (:179), `Motion::pose_at` (:319), `Pose` (:355)
- `src/crates/concat-core/src/shader.rs` — `RevealMap` (:220-290)
- `src/crates/concat-core/src/timeline.rs` — `Clip::pose_at` (:307), `transform_at` (:293), `fraction_at` (:275)
- `src/crates/concat-host/src/titles.rs` — title baking (:440-490), `reveal_of` (:1002), `title_style` (:1017)
- `src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl` + `effect.toml` — the reveal shader (alpha gate only)
- `src/crates/concat-effects/src/catalogue.rs` — `shader_passes_at` (:1220); `src/crates/concat-effects/src/applied.rs` — `params_at` (:52)
- `src/crates/concat-export/src/flatten.rs` — `motion()` (:542), `links()` (:491), `share_of` (:376); `src/crates/concat-export/src/lib.rs` — `passes_at` (:2832)
- `src/crates/concat/src/studio/inspector.rs` — `apply_caption_animation` (:541), `set_caption_reveal` (:518), `set_caption_motion` (:485)
- `src/crates/concat/src/lib.rs` — library pushed to Slint (:689-728)
- `src/crates/concat-text/src/lib.rs` — `TitleStyle` (:82), `WordRect` (:178), shadow blur (:1319, :1784-1917)
- `src/crates/concat/src/presets.rs` + `src/crates/concat/text-presets/concat.*/preset.toml` — preset `reveal`/`animation`
