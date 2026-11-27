# CapCut-like redesign of Concat — notes

Date: 2026-11-26. Work done in `~/workspace/concat/` only (jub0t/Concat,
v0.2.13 checkout (redesign 0.2.12 se rebase hua)). No CapCut or Captions.ai assets, names, logos or
trademarked wording were copied: every new caption style is an original
recreation in its own wording, built only from fonts already bundled with
Concat. No Windows `.exe` was built in this run (see "Windows exe next
step" below).

## What changed

### Interface — sky-blue default, CapCut proportions

- `src/crates/concat/ui/theme/dark.slint` and `light.slint`: the accent
  list now starts with Sky instead of Lime, so a fresh install opens on
  the blue a consumer editor's Export button and playhead wear. The
  playhead in both palettes is now sky blue too (dark `#5fb8ff`, light
  `#1f66d1`), where it was lime. Comments that named lime as the default
  were updated in both palettes and in `theme.slint`, `lib.rs` and
  `prefs.rs`. A remembered accent is matched by name, so an existing
  user's saved "lime" still resolves to lime, just at its new position.
- `src/crates/concat/ui/theme/theme.slint`: `accent-names` reordered to
  `["Sky", "Lime", "Violet", "Rose", "Amber", "Mint"]`; the custom-accent
  swatch comment updated to match.
- `src/crates/concat/src/dock.rs`: `default_dock()` is now explicitly the
  consumer-editor arrangement — library left, monitor centre, inspector
  right, timeline under the library and the monitor. Proportions changed
  from library 0.32 / timeline 0.40 to library 0.28 of the remaining width
  (~0.22 of the window) and timeline 0.35 of the height; inspector stays
  0.22 of the width. Re-docking is untouched: this is only the opening
  arrangement, and every seat can still be dragged, split and closed.
  New test `the_default_dock_is_a_capcut_like_editor` pins the geometry
  on a 1600x900 window.
- `src/crates/concat/src/prefs.rs`: the accent test fixture `NAMES` now
  mirrors the new order (`["Sky", "Lime", "Violet"]`), the round-trip
  test expects sky at index 0, and `no_accent_is_the_first` pins that
  the first accent is Sky.
- Export was already a prominent accent-coloured button in the top bar
  (`ui/title-bar.slint`, `export-clicked`), so it needed no change — the
  sky accent is what makes it read as CapCut's blue Export. The left
  tabs were already real and already include a "Text & Captions" page
  with Styles / Languages / Captions tabs
  (`ui/workspace/media-pane.slint`, `mediaPane.textAndCaptions`), so no
  tab was added and no fake Stickers/Effects tab was invented.

### Caption templates — 14 new static text presets

New folders under `src/crates/concat/text-presets/`, each a `preset.toml`
in the existing format exactly. They load with no Rust change:
`crates/concat/build.rs` embeds every folder under `text-presets/` at
build time, `presets::builtin()` reads them, the Text page shows them
(`studio.text_presets`) and the Captions sheet offers them through its
style search (`studio.caption_styles`, remembered as
`Preferences::caption_style`). New test `the_caption_styles_ship` pins
all fourteen ids; the existing tests already check that every shipped
preset parses and that its words are drawn in its own bundled face.

#### CapCut-style set (8)

| id | name | font / weight | size | colour / stroke / plate | offsetY | order |
|---|---|---|---|---|---|---|
| `concat.karaoke-pop` | Karaoke Pop | Montserrat 900 | 0.085 | white, 0.014 black stroke; first word in #ffe14a via `runs` | 0.3 | 35 |
| `concat.word-pop` | Word Pop | Inter 900 | 0.09 | white on #1f66d1 blue plate | 0.3 | 36 |
| `concat.bounce` | Bounce | Bangers 400 | 0.12 | #ffe14a, 0.008 #111111 stroke | 0.3 | 37 |
| `concat.typewriter` | Typewriter | Google Sans Code 400 | 0.055 | #e6edf3 on #0d1117e6 plate, left-aligned | 0.3 | 38 |
| `concat.neon-glow` | Neon Glow | Montserrat 900 | 0.10 | #00f0ff, 0.006 #00333d stroke, shadow on | 0.3 | 39 |
| `concat.highlight` | Highlight | Inter 700 | 0.085 | #111111 on #ffe14a yellow plate | 0.3 | 43 |
| `concat.bold-pop` | Bold Pop | Anton 400 | 0.13 | white, 0.012 black stroke | 0.3 | 44 |
| `concat.wave` | Wave | Pacifico 400 | 0.11 | #ff6fb5, 0.004 #3a0b2a stroke | 0.3 | 45 |

#### Captions.ai-style set (6)

The Captions.ai homepage itself lists no official style catalogue (only
a FAQ), so these looks were verified against third-party reviews and
write-ups, not against Captions.ai's own assets — and nothing of
theirs was copied. The names below are descriptive labels for styles
seen in the wild; they claim no affiliation with Captions.ai, CapCut,
or any creator. Word Pop, Neon Glow and Bounce already exist in the
CapCut-style set above and were not duplicated.

| id | name | font / weight | size | colour / stroke / plate | offsetY | order |
|---|---|---|---|---|---|---|
| `concat.hormozi-pill` | Hormozi Pill | Montserrat 900 | 0.08 | white on #e63b12 red-orange plate, 0.006 black stroke | 0.3 | 46 |
| `concat.mrbeast-bold` | MrBeast Bold | Archivo Black 400 | 0.16 | #ffe14a, 0.012 black stroke | 0.3 | 47 |
| `concat.karaoke-highlight` | Karaoke Highlight | Inter 900 | 0.075 | white, 0.01 black stroke, lower third | 0.35 | 48 |
| `concat.keyword-colour` | Keyword Colour | Montserrat 800 | 0.08 | white, 0.01 black stroke; keyword in #5fb8ff via `runs` | 0.3 | 49 |
| `concat.clean-minimal` | Clean Minimal | Inter 600 | 0.06 | white, 0.006 black stroke, no shadow, lower third | 0.35 | 53 |
| `concat.emphasis-supersize` | Emphasis Supersize | Anton 400 | 0.09 | white, 0.01 black stroke; lead word 1.6x via `runs` `fontScale` | 0.3 | 54 |

What each original equivalent stands in for, and what it cannot do
yet (all static — see "Animation" below): Hormozi Pill is the heavy-caps
look with a coloured block behind the words, but one plate covers the
whole line — per-word coloured blocks need per-run backgrounds, which
`TextRun` does not have. MrBeast Bold is the very large bright look, but
without tilt — `TextStyle` has no rotation. Karaoke Highlight is the
full-line look the spoken word lights up on, but the light-up itself is
missing (no word timings). Keyword Colour and Emphasis Supersize use
static `runs` (colour / `fontScale`), which survive on titles but are
stripped on caption lanes by `caption_look()`. Emoji insertion, speaker
colours and AI emojis were not attempted: there is no emoji pipeline in
a caption look.

All fonts are already bundled in `crates/concat-text/fonts/` (SIL OFL /
Apache 2.0 as licensed there); no font file was added. Orders 35–39,
43–49 and 53–54 were free slots that group the new styles after the main
Latin set.

## Animation: investigated, NOT added

`TextStyle` (`crates/concat-project/src/model.rs`) has no animation
field, and `CaptionLook` is only `TextStyle + offset_y`. The captions
pipeline (`crates/concat-host/src/captions.rs`) builds a look with
`caption_look()`, which copies a preset's style but clears `runs` and
`content`, and a `CaptionCue` carries only `start`, `duration` and
`text` — no per-word timings. So a true karaoke word-highlight (each
word lighting up as it is spoken), a pop/bounce/typewriter motion, or a
wave cannot be expressed in the project format today, and adding one
would touch the model schema, the API schema, the host captions code,
the Captions sheet, the title renderer and export — invasive, and a
field no renderer reads would be a fake. Nothing was added; the
fourteen presets above are static looks, and the karaoke-pop preset's yellow
first word only survives on titles (captions strip `runs`). Likewise
there is no glow/blur field in `TextStyle` (only a `shadow` boolean),
so Neon Glow is bright cyan + dark stroke + shadow, not a real glow.

What real animation support would need: per-word timings from the
transcription step, a `CaptionLook.animation` (or per-cue animation)
field with a schema version, title-renderer support for word-timed
highlighting and for pop/bounce/typewriter/wave motion, and export
parity — a separate piece of work, not this run.

## CapCut-vs-Concat gap: closed and remaining

Closed in this run: default accent and playhead now sky blue; opening
layout in CapCut proportions (library / preview / inspector / timeline);
fourteen CapCut- and Captions.ai-style caption looks, wired into both
the Text page and the Captions style picker.
Still open: animated caption templates (see above); no real glow; no
tilt; no per-word coloured blocks; no emoji/speaker-colour features;
the interface is Concat's own dark theme, not a pixel copy of CapCut's
or Captions.ai's; Templates/Effects/Transitions tabs are Concat's own
real ones, and nothing was faked to look like either app's catalogue.

## Tests

- Baseline before changes: `cargo test -p concat-project --lib` —
  **264 passed, 0 failed** (toolchain 1.93.1 installed via rustup).
- `cargo fmt --check -p concat -p concat-project` — **pass, exit 0**
  (re-run after the second preset batch too).
- `cargo test -p concat --lib` — **could NOT complete on this VM.**
  The run hit four environment walls in turn, each fixed except the
  last: (1) the first run was cut off by a runtime restart, no result;
  (2) `ffmpeg-sys` needs `libclang` — installed `libclang-dev` 18 via
  apt; (3) `ort-sys` could not download its prebuilt ONNX Runtime
  binary (`cdn.pyke.io` returns 403 through this VM's egress proxy) —
  worked around by taking `libonnxruntime.so.1.28.0` from the PyPI
  `onnxruntime==1.28.0` wheel and pointing `ORT_LIB_LOCATION` at it
  with `ORT_PREFER_DYNAMIC_LINK=1`; (4) `concat-media` needs FFmpeg 9
  APIs (`av_frame_side_data_new`, `AVCodecContext.decoded_side_data`)
  but the system dev libraries are FFmpeg 6.1.1 — worked around with a
  BtbN FFmpeg master shared build (libavcodec 63) via `FFMPEG_DIR`.
  With all four fixed the build got as far as compiling the `concat`
  crate itself, and then a single `rustc` for that crate was
  OOM-killed (SIGKILL, exit 137) — twice, at `CARGO_BUILD_JOBS=2` and
  at `1`. `cargo check -p concat --lib --tests` was OOM-killed the same
  way, and a retry with `CARGO_PROFILE_DEV_DEBUG=0` was OOM-killed
  too, on the same crate. This VM has ~6 GB RAM and no usable swap
  (`swapon` is not permitted in this container); the `concat` crate
  (Slint-generated UI code included) needs more than that for one
  rustc, in test, check, debug and no-debug mode alike. So the new
  preset test (`the_caption_styles_ship`, fourteen ids), the dock
  geometry test and the accent tests were **never executed** here.
  `cargo clippy -p concat` was not run either, for the same reason.
- What WAS verified, in place of the un-runnable tests: a standalone
  harness at `~/workspace/preset-harness/` that copies the parsing
  structs and the `over()`/`parse()` logic from
  `crates/concat/src/presets.rs` verbatim and runs them against the
  real `concat-project` schema types and the real bundled-font check
  from `concat-text`. Result: **HARNESS PASS** — all **59** shipped
  preset folders parse (45 pre-existing + 14 new; the brief's "42" was
  a miscount), ids unique, `default` first by order, all fourteen new
  ids present with the order and face the tables above promise, the
  three `runs` presets keep exactly 1 run each after `tidy_runs()`,
  and **0 font-coverage failures** (the same check the in-crate test
  does, including its Abril Fatface sanity assertion).
- The edited Slint theme files ARE compile-validated: the `concat`
  build script (`slint-build`) ran them in the test/check runs and
  reported only pre-existing warnings (deprecated `viewport-height` in
  `modal.slint`, unused `TextLink` in `start.slint`), no errors.
- The Rust edits in `dock.rs`, `prefs.rs`, `lib.rs` and the new test in
  `presets.rs` were reviewed line by line against the diff (dock
  geometry math, accent-index change, comment-only lib.rs edits) but
  were **not typechecked** on this VM — the OOM above blocks any
  compile of the `concat` crate here. A machine with 16 GB RAM (or a
  CI runner) should run `cargo test -p concat --lib` straight away;
  it will need the same four environment fixes above (libclang,
  an ONNX Runtime library, FFmpeg 9 dev libraries, and the 1.93.1
  toolchain).
- NOT verified: a real Windows run, a real video export, the editor
  window opening (no display on this VM), and no Windows setup.exe was
  built — see below.

## Windows exe next step

A Windows setup.exe cannot be built from this Linux VM in this run: it
needs a Windows machine (or a Windows CI runner) with Rust 1.93.1, the
FFmpeg 7+ development libraries (the BtbN `win64-gpl-shared` build,
`FFMPEG_DIR` pointed at it), cmake and a C++ compiler, plus the
Windows SDK's `rc.exe` for the `.exe` icon (see `build.rs`). From a
source checkout on Windows: `cd src`, `cargo build --profile app -p
concat`, then the installer packaging the project already uses for its
releases. Any build that ships must keep the AGPL-3.0-or-later licence
and the Concat trademark rules in `TRADEMARK.md` in mind.
