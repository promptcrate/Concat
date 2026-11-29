# Cupcat — rework notes

Fork of [jub0t/Concat](https://github.com/jub0t/Concat) (open-source CapCut-alternative
video editor, Rust, AGPL-3.0). Branch: **`cupcat-rename-anim`** (off
`capcut-redesign-013`). No push, no tags yet — the parent handles the CI build
and delivery.

What the user asked (28 Nov 2026, Roman Urdu, paraphrased): rename the app to
**Cupcat**, add CapCut-like caption animations and styles, logo in CapCut's
style, caption library 100+ distinct presets, then the full CapCut catalog
(KF-05). Standing rules: never copy CapCut's / Captions.ai's / ClipUtils' /
any tool's actual templates, assets or logo file — everything is recreated
originally in the same style. Never add a field/key nothing reads. Internal
Rust crate names (`concat-*`) and the project-file `"concat"` key are
unchanged — only product strings, binary, installer and artifacts are
renamed.

## Phase 1 — Rename (done, verified)

Product strings `Concat` → `Cupcat`: window title (`ui/app.slint`),
`[[bin]] name = "cupcat"` (package name `concat` kept), `build.rs` icon
`cupcat.ico` + ProductName/FileDescription "Cupcat",
`assets/windows/concat.iss` → `cupcat.iss` and `concat.wxs` → `cupcat.wxs`
(AppName, dirs, OutputBaseFilename, URLs; AppId GUID
`{{7B1E5C3A-3B9E-4F0B-9C6D-2F1D0C0A0C47}}` and UpgradeCode kept exactly so
Cupcat upgrades Concat in place), `build-app.yml` artifact/stage/bundle names
`Cupcat-*`, CFBundleName/DisplayName, smoke `cupcat --version` /
`cupcat --smoke` (`cargo build -p concat` kept), `release.yml` name +
pattern `Cupcat-*`, README/docs prose, 27 locales (values), Android app
label. 177 files changed (pure rename, +1883/−1883). Greps clean: zero
`concat.iss` / `concat.wxs` / `concat.ico` / `concat_logo_` / `Concat-`
(yml/iss/wxs/rs/slint) repo-wide. rustfmt clean on 49 touched Rust files.

Bug fixed by the coordinator: `build-app.yml:760` staged the Linux icon as
`stage/$name/concat.png` while packaging expects `$STAGE/cupcat.png` — fixed
to `cupcat.png`.

Deliberately left: crate names, project-file `"concat"` key, legal files
(TRADEMARK.md, CLA.md, LICENSE, LICENSING.md, THIRD_PARTY_NOTICES.md),
jub0t/Concat URLs, Android applicationId `app.concat.editor`, font files
`NotoSans*-Concat.*`, locale KEYS (`start.notConcatProjectFolder`,
`settings.servesConcatApiWhile` — values say Cupcat; keys are identifiers),
internal Rust identifiers (`ConcatState`, `LoadConcat`, …), internal
thread/GPU log labels ("concat export read", "concat mcp: …"), and the
standalone dev binary `concat-mcp` (`crates/concat-mcp/src/bin/concat-mcp.rs`
— file name kept; its doc comments now say `cupcat --mcp`).

**Open decision (flagged for the parent, do NOT change unilaterally):**
updater tension — the in-app updater/model mirror still fetches from
`jub0t/Concat` releases (`crates/concat-host/src/models.rs:36`
`REPO = "jub0t/Concat"`), but asset names are now `Cupcat-*`; if the fork
publishes under promptcrate/Concat, the updater will look for `Cupcat-*`
files in upstream releases that don't exist. Moving `REPO` to the fork is a
follow-up call.

## Phase 2 — Logo (done, verified — USER-SUPPLIED image, 28 Nov 2026)

**Logo source = the user's own image** (his order: "logo tum yai lgao"):
`/home/hatch/workspace/user/media_library/image/a56b54a9-bed2-4bb9-9b9a-fcd1375a769b.png`
— verified 1254×1254 PNG, RGB. Black rounded-square app icon with a white
geometric ribbon/blade mark and a 4-point sparkle star. The user's file was
never written to or deleted; all work was done on copies.

What was done (mechanical only — the mark was never redrawn):

- Master copied verbatim to `assets/cupcat_logo_1254.png`.
- The tile fills the frame edge-to-edge except the rounded corners, which
  are white canvas — so the icon set got a mechanical background fix:
  corner-connected near-white (all channels ≥ 250) flood-filled to
  transparent. The white mark is enclosed by black, so the fill cannot
  reach it (verified: 84,329 opaque white pixels kept = the mark; 44,386
  transparent corner pixels).
- Icon set generated from the fixed master with Lanczos downscaling:
  `assets/icons/cupcat_logo_{512,256,128,64,32,16}.png` (RGBA),
  `assets/cupcat_logo_512.png`, `assets/cupcat-mark-dark.png` (same 512
  content), `assets/icons/cupcat.ico` (6 PNG-compressed entries:
  256/128/64/48/32/16, 49,790 bytes, verified entry table via PIL).
  Generator: `/tmp/make-cupcat-icons-from-user-image.py`.
- 512 render viewed: black rounded-square tile, white ribbon mark +
  sparkle, transparent corners — reads clearly.
- All references already pointed at these filenames, so NO re-pointing was
  needed: `build.rs` (`assets/icons/cupcat.ico`), `ui/app.slint`
  (`cupcat_logo_256.png`), `cupcat.iss` SetupIconFile, `cupcat.wxs`
  Icon/ARPPRODUCTICON, `build-app.yml` iconset lines
  (`cupcat_logo_{16,32,64,128,256,512}.png`) + Linux stage
  (`cupcat_logo_256.png` → `cupcat.png`). Every referenced path verified
  to exist.
- Superseded drawn mark REMOVED: the hand-drawn SVG
  (`assets/new_cupcat_logo_512_rounded_light_theme.svg`) and its generator
  (`scripts/make-cupcat-logo.py`) are deleted — the user's image replaces
  that plan entirely. (The earlier drawn mark was a bold white cup with cat
  ears on a near-black tile; it is gone, do not restore it.)
- Toolchain fact: PIL 10.2.0 available; NO ImageMagick/rsvg/inkscape/
  cairosvg on this VM — PIL + pure-Python ICO writer was the path;
  `scripts/generate-icons.sh` could not run.
- Verification of the icon in the built app/window: referenced paths
  resolve (checked above); the CI smoke test (`cupcat --version` /
  `cupcat --smoke`) confirms the exe icon at build time.

## Phase A — Caption animations (done, verified)

Lane-level motion on `CaptionLook` (chosen because `ItemPatch.motion`
already exists and `Titles::clips()` already flattens `picture.motion` into
`ExportClip.motion`, so motion reaches monitor AND export with no titles.rs
change).

- `src/crates/concat-doc/src/model/look.rs`: `CaptionLook.motion: Motion`
  (default `Motion::default()`).
- `src/crates/concat-doc/src/file/form.rs`: CaptionLook put/get carry
  `motion` (old files load with default).
- `src/crates/concat-doc/src/commands/project.rs`: `place_captions` and
  `set_caption_look` copy `look.motion` onto items.
- `Command::AddTextClip.motion: Option<Motion>`
  (`src/crates/concat-doc/src/commands/mod.rs`; `Command` has no serde
  derive, so no serde default needed).
- `src/crates/concat-api/src/wire.rs`: `CaptionLook.motion` /
  `AddTextClip.motion: Option<ClipMotion>` (`#[serde(default)]`).
- `src/crates/concat-host/src/captions.rs`: `caption_look` / `place_captions`
  gain a motion param.
- `src/crates/concat/src/presets.rs`: `[animation]` table parsing into
  `TextPreset.animation: Option<Motion>` — inline tables
  `enter = { move = "pop", seconds = 0.25 }`,
  `cycle = { loop = "pulse", seconds = 1.0, amount = 1.0 }`; names validated
  against the real `concat_core::motion::Move::parse` / `Cycle::parse`
  (14 moves: pop, drop, fade, slide-up/down/left/right, zoom-in/out, rise,
  spin, flip, swing, squash; 9 cycles: pulse, heartbeat, float, wiggle,
  sway, jitter, spin, flicker, breathe); unknown name drops only that entry;
  seconds clamped 0.05–5.0, amount 0–2; empty motion normalises to `None`.
- `src/crates/concat/src/studio/placing.rs`: `add_title` passes
  `preset.animation`.
- `src/crates/concat/src/panes/captions.rs`: `caption_base()` returns
  `(Option<Title>, Option<Command>, Motion)`; all 3 call sites updated.
- 14 existing presets got fitting motions (karaoke-pop pop 0.25, word-pop
  pop 0.2, bounce drop 0.4, typewriter static by design + comment, neon-glow
  fade 0.3 + breathe, highlight zoom-in 0.25, bold-pop pop 0.3, wave float
  cycle, hormozi-pill pop 0.25, mrbeast-bold zoom-in 0.3, karaoke-highlight
  fade 0.2, keyword-colour pop 0.2, clean-minimal fade 0.25,
  emphasis-supersize zoom-in 0.3); 2 new presets: `concat.slide-up`
  (order 64) and `concat.spin-in` (order 65).
- Animate panel already works on captions (no UI rebuild):
  `ui/workspace/config-pane.slint:402`, `ui/inspector/clip-inspector.slint:3285`,
  `studio/inspector.rs:308-314`, `studio/keyframes.rs:1204,1276-1291`,
  `studio.rs:2306-2308` (+ test `a_motion_picked_in_the_inspector_is_committed`).
- Harness (`~/workspace/preset-harness/`): repointed from the removed
  `concat-project` crate to `concat-doc` + `concat-core`, stale `over()`
  rewritten, animation structs copied verbatim, count check now a floor
  (≥61). It FAILs on an unknown animation name.

Verification (coordinator re-ran): `cargo test -p concat-doc --lib` **84
passed, 0 failed**; full `cargo test -p concat-doc` 303 passed, 0 failed;
`cargo test -p concat-core --lib` 96 passed, 0 failed;
`cargo fmt --check -p concat -p concat-doc -p concat-host -p concat-api`
pass; preset harness PASS.

**Not verified on this VM (pre-existing env blockers, not this code):**
`cargo check/test -p concat-host/-p concat-api/-p concat-mobile/-p concat`
fail because ort-sys's prebuilt ONNX binary 403s from `cdn.pyke.io`, and
`concat-media` at HEAD fails against this VM's FFmpeg
(`av_frame_side_data_new` / `AVCodecContext.decoded_side_data` absent from
the installed ffmpeg-sys bindings, libavcodec 60.31.102 vs system ffmpeg
8.1.2). One real bug found by re-reading and fixed but NOT compiler-verified:
the first `wire.rs` `caption_look()` edit shadowed the `motion()` converter
(`Some(motion) => motion(motion)?` → fixed to `Some(held) => motion(held)?`).
**CI must run `cargo check -p concat-api` (and the other blocked crates) to
confirm `wire.rs` and the rest.** Full `cargo test -p concat` OOMs on this
6 GB VM — do NOT run it; CI typechecks the rest. The old "264 tests in
concat-project" baseline is stale: `concat-project` was removed upstream in
0cfcaa6b, replaced by `concat-doc`.

## Motion pass (done, verified)

Scripted pass (`/tmp/motion_pass.py`, fix `/tmp/motion_pass_fix.py`) added
fitting `[animation]` sections to every preset that lacked one, by family
(karaoke → fade, pop → pop, bounce → drop, neon → fade + breathe, wave →
float cycle, gradient → zoom-in, cinematic → slow fade, news → slide-up,
etc.). The first run wrongly marked 49 presets static (a no-rule-matched
bug); the fix gave 44 of them fade 0.25. Result: **418 of 423 presets
animated; only the 5 real typewriter presets stay static** (per-character
reveal is not a motion — documented in each file).

## Rename fold-in (done, verified)

After Phase A landed, the coordinator renamed the remaining user-facing
"Concat" strings Phase A touched: `concat-api/src/lib.rs` refusal messages
("a Concat window" / "another Concat process" → Cupcat, plus the
`` `concat --mcp window` `` hint → `` `cupcat --mcp window` `` and its
tests) and `concat/src/studio/text.rs` ("Concat's fonts" → "Cupcat's
fonts"), plus all backtick CLI invocations repo-wide
(`concat --mcp/--schema/--software/--smoke` → `cupcat --…`, 14 sites).
`cargo fmt --check` passes on the touched crates. The API-crate edits are
string-literal swaps only, but `concat-api` cannot compile on this VM (see
env blockers above) — **CI must verify**.

## Caption library — 483 presets (verified)

**Harness: 483/483 files parse, 0 failed, 0 unknown animation names,
0 font-coverage failures. HARNESS PASS.** Orders 0–491, no duplicate ids,
no duplicate orders. 478 animated, 5 static (typewriter family only).
53 presets carry `reveal = true` (31 karaoke/highlight family from Phase B
+ 22 animation-library reveal presets). Superseded 29 Nov 2026 by the
CaptionCraft studio port at the end of this file: 603 presets, 110
animations, 99 reveal.

Rules that bound every wave: every preset differs from every other in at
least one visible parameter (font, weight, colour, stroke, box/pill/
underline, highlight colour, size, position, or motion). No preset claims
to BE any tool's official style; ids are descriptive. ClipUtils Pro's 19
styles were NOT built (names not listed anywhere — must not be invented).
Captions.ai publishes NO official style list (homepage only claims "100+
caption styles") — our variants are original recreations of verified
patterns (karaoke highlight, sentence pop, bounce, neon glow, speaker
colours, Emphasis/Supersize).

- **Wave 1 (90, orders 70–159):** 33 ClipUtils-style variants (Highlight ×4,
  Box ×5, One-word ×4, Word-by-word ×4, Clean ×4, Pill ×4, Underline ×5,
  Rainbow ×3), 15 Neon/Glow, 14 CapCut extensions, 10 Captions.ai
  extensions, 6 position/size, 12 genre. Fonts: Montserrat, Inter, Anton,
  Archivo Black, Bangers, Pacifico, Google Sans Code, Hanken Grotesk, Abril
  Fatface, Bebas Neue, DM Serif Display, Lobster, Londrina Solid.
- **Wave 2 — Captions.ai (22, orders 160–181):** karaoke-highlight
  yellow/green/magenta/white-on-black, sentence-pop ×4, bounce-blue/pink/
  green/outline-yellow, speaker two-tones ×4, emphasis yellow/green/pink/
  white-dark, neon-white-cyan, neon-amber-warm.
- **Wave 3 — researched catalog (50, orders 182–231):** PublishQ variants 12
  (lava-gradient ×3 via runs ramps, normal, subtitle, beast-brutal,
  karaoke-amber, pill-coral, typewriter-cyan, bounce-coral), CapCut Desktop
  templates 12 (classic-white, bold-impact, highlight-word-lime,
  youtube-style red/dark, tiktok-style-tight with tracking −0.01, gradient
  sunset/ocean, outline-only-white with fill `#ffffff00`, minimal-grey),
  Impact family 6 (stomp-heavy, stamp-plate, glitch-rgb, shake-impact,
  flip-clock, rotate-highlight), EditClips/CAPWAV/Shortzly 10, template
  categories/ART 10 (bubble-badge, banner-ribbon, box-frame, handwritten,
  bold-block-huge, subscribe-red, metallic-chrome, pop-art-dots).
- **CapCut catalog A+B+E (100, orders 232–331):** A — auto-caption 10 + 8
  colour/font variants (classic-white-bold/centre, bold-impact-yellow/blue,
  highlight-word-pink/cyan, karaoke-blue, boxed-white/green, minimal-white/
  centre, youtube-style-light, tiktok-style-yellow/centre,
  gradient-purple-pink/fire, outline-only-yellow/cyan). B — 15 template
  categories (Bubble/Badge ×3, Banner/Ribbon ×2, Box/Frame ×2,
  Neon/Glow ×2 as `neon-outline`, Handwritten ×2, Bold/Block ×3, Lower
  Third ×2, Price Tag/Sale ×3 — new family, Social/Subscribe ×2,
  Minimal/Clean ×2, Retro/Vintage ×2, 3D/Perspective ×2, Gradient Fill ×2,
  Outline Only ×1, Split Color ×1). E — 51 animation presets (In 22, Out
  13, Combo/Loop 16) with deliberately uniform base looks so motion is the
  differentiator.
- **CapCut catalog C+D (100, orders 332–431):** C — all 15 ART groups, 4–6
  variants each (Metallic & Chrome 5, Neon & Glow 5, Outline & Stroke 5,
  Gradient & Color Fill 6, 3D & Extruded 5, Texture & Material 6, Shadow &
  Depth 5, Retro & Vintage 6, Cartoon & Playful 5, Dark & Dramatic 5, Pink &
  Purple 4, Red & Warm 5, Gold & Luxury 5, Teal & Cool 4, Multicolor &
  Psychedelic 4). D — 25 animated-template presets across 16 of the 19
  categories (Minimal Titles, Cinematic Titles, Social Media, Lower Thirds,
  Call-to-Action, Lyric/Quote, Counter/Number, Intro/Outro, Split Text,
  Glitch Text, Bounce/Pop, Slide/Wipe, Zoom/Scale, Rotate/Spin,
  Shake/Wobble).

### Honest limits (what is real vs approximate)

- **Neon is outline + dark stroke + shadow, NOT a true blur glow** (the
  renderer has no blur/glow field; `TextStyle` only has a `shadow`
  boolean). Names say "neon-outline" accordingly.
- **"One word" / "Word by word" presets are the LOOK for single-word
  display only** — the app does not split cues word-by-word (Phase B/C
  change the reveal, not the splitting).
- **Speaker-colour presets are two-tone LOOKS only** — no speaker
  diarisation.
- **Glitch/shake are colour-split / heavy-contrast looks** — no
  displacement exists in the renderer.
- **3D looks are faked** with stroke + plate (named `*-look`).
- **Texture/material looks (wood, marble, fire, galaxy, …) are colour /
  gradient approximations** — the renderer has no texture fill; never
  claim a texture that is not rendered.
- **Shadow variants are faked** — the renderer has only a shadow boolean,
  no offset/inner/perspective parameter.
- **Emoji-accent variants SKIPPED** — no bundled font covers emoji, no
  emoji pipeline.
- **E-motion approximations:** the loader has a single enter move, so a
  true fade+slide combo is impossible — "Fade In Up/Down/Left/Right" are
  slide-* at a slow 0.5s. Same-move families differ only by timing in a
  few places: bounce-in/stomp/drop-in are all drop (0.4/0.3/0.45s);
  fade-out vs dissolve differ only in exit-fade timing (0.3 vs 0.5s);
  scale-up vs expand (zoom-in 0.3 vs 0.5s); compress vs scale-down
  (zoom-out 0.5 vs 0.3s). Elastic is pop-based, Tilt is swing-based —
  named honestly.
- **Skipped (renderer cannot do them):** Blur In, Evaporate,
  Particle/Sparkle, Handwriting Reveal, Color Shift, Typewriter Loop.
  Depth-only variants skipped where an existing look already covers them
  (Brushed Metal, Offset Outline, Embossed/Debossed, plain Rainbow,
  Neon Sign with backing, Gold Glitter/Gradient/Embossed, Ocean Blue,
  Cyan Electric, Red Neon, Orange, Gold on Red, Pink Neon, Rose, Water,
  Grass, Concrete, Carbon Fiber, Leather, Inner/Perspective shadow,
  Smoke/Mist, Comic Book, Pixel/8-bit, Western, Typewriter as a new
  preset — 5 typewriter presets already exist).
- **Caveats to verify in a harness render:** `outline-only-white` fill
  alpha `#ffffff00` (painter is straight-alpha RGBA and carries fill alpha
  per `concat-text/src/colour_glyphs.rs`, so likely honoured);
  `bold-impact-red` shares its base tuple with `bold-pop`, differs only by
  a red run; `tiktok-style-tight` tracking −0.01 (schema accepts, no clamp).
- **Fonts:** "Caveat Brush" (`handwritten-brush`) and "Hammersmith One"
  (`normal-centre`) ARE bundled
  (`src/crates/concat-text/fonts/CaveatBrush-Regular.ttf`,
  `HammersmithOne-Regular.ttf`, with licences) — the earlier wave briefs
  just listed fewer fonts than the tree ships.

### Caption animations — 92 distinct animations (50+ target met)

Counting rule: distinct (enter move, exit move, cycle) triples;
timing-only differences do NOT count; (None,None,None) counts as one
triple. The starting point was already 54 distinct triples across 423
presets — the gap was coverage, not count: all exit-only and all
cycle-only triples were missing, and the 31 reveal presets used only 3
triples (`fade`, `pop`, `zoom-in`).

New in orders 432–491 (60 presets, +38 triples → **92 total**; reveal
triples 3 → 25; reveal presets 31 → 53):

- **Exit-only (14):** exit-fade, exit-slide-up/down/left/right,
  exit-zoom-in ("Grow Out"), exit-zoom-out ("Shrink Out"), exit-pop,
  exit-drop, exit-rise, exit-spin, exit-flip, exit-swing, exit-squash.
- **Cycle-only (8):** pulse-cycle, breathe-cycle, jitter-cycle (Shake),
  sway-cycle (Swing Loop), spin-cycle (Rotate), flicker-cycle (Flash),
  heartbeat-cycle, wiggle-cycle.
- **Mirrored In/Out (13):** slide-up/down/left/right-in-out, pop-in-out
  (Impact Pop), drop-in-out, spin-in-out, flip-in-out, swing-in-out,
  squash-in-out (elastic), rise-in-out (Fade In Up mirrored),
  scale-up/down-in-out.
- **Entrance + loop (3):** float-in-up, float-in-down, motion-mix
  (spin + float).
- **Reveal (22):** karaoke-reveal-rise/slide-up/slide-down/slide-left/
  slide-right (honest "wipe" mapping)/drop (Stomp karaoke)/spin/flip
  (Flip Clock)/swing/squash (Elastic karaoke)/zoom-out ("Karaoke
  Compress"), karaoke-grow-look (pop + pulse + reveal),
  karaoke-scale-pulse, highlight-float, karaoke-breathe, karaoke-glitch,
  karaoke-flicker (Neon Flicker karaoke), karaoke-heartbeat,
  karaoke-float, karaoke-wave, highlight-zoom-rotate, karaoke-stomp.

Motion semantics (read from `concat-core/src/motion.rs`): fade = opacity
only; slides = position only (full frame); zoom-in/out = scale + fade;
pop = overshoot scale + fast fade; drop = fall from above with bounce in /
gravity fall out, no fade; rise = float up 0.12 frame + fade (so "Fade In
Up" = rise); spin = 360° rotation + shrink + fade; flip = card-flip
squash on X; swing = damped ±40° rotation + fade; squash = elastic
stretch (the only true elastic move). Cycles: pulse/heartbeat scale,
float bob + tilt, wiggle fast rock, sway slow lean, jitter random twitch,
spin continuous rotation, flicker opacity dips, breathe slow opacity. A
preset has exactly ONE enter, ONE exit, ONE cycle — no combined fade+slide
move exists.

Skipped (same renderer limits): Blur In, Evaporate, Particle/Sparkle,
Handwriting Reveal, Color Shift, Typewriter (per-letter reveal is not a
motion; 5 static typewriter presets already exist), Fade In Down/Left/
Right (no combined fade+slide — covered by plain Slide Down/Left/Right),
Neon Flicker / Jitter / Tilt as separate presets (same flicker/jitter/sway
mechanism as Flash/Shake/Swing loop), `stack` and `split` as new presets
(no mechanism; `split-text-slide` already covers Split).

Honesty calls: `karaoke-grow-look` is named a "look" because per-word
scale/pop does not exist — it is whole-caption pop + pulse under a
word-by-word reveal. `karaoke-reveal-slide-right` is the honest "wipe"
(slide + reveal), not a true wipe. Elastic is `squash`; Tilt is `sway`.

Verification: tomllib parse of all 483 files OK; ids/orders unique;
harness PASS (483/483 parsed, 0 failed, 0 unknown animation names,
reveal 53, 0 mismatches).

## Phase B — word-by-word reveal (done, verified where the VM allows)

New effect package `src/crates/concat-effects/packages/concat.caption-reveal/`
(`effect.toml`, `effect.wgsl`, `fixtures.toml`): one keyframed param
`progress` 0..1 (`animate = true`, default 0). The shader gates on the
prelude's `reveal_order(uv)`: `sample(uv)` with alpha zeroed where
`reveal_order(uv) > params.progress`, shown as painted otherwise. No
per-word scale/pop — RevealMap encodes word order only, so this is
visibility gating only, and the manifest description says so. Off a title
the identity map reads 0 everywhere, so the gate is always open (a no-op).
Fixtures pin default/min/max probes plus progress 0.5 and 1.0 probes.

Reveal-map wiring confirmed by reading: every title clip gets a reveal map
in export regardless of effects — `concat-host/src/titles.rs` attaches
`Some(reveal)` for `Painting::Title` (and `None` for shapes),
`concat-export/src/resolve.rs` carries it in `reveal_maps` keyed by clip,
and `concat-export/src/lib.rs:passes_at` hands it to
`Catalogue::shader_passes_at`. A clip carrying this effect gets its map
with no extra export plumbing.

Plumbing (mirrors the Phase A motion design):

- `CaptionLook.reveal: bool` (default `false`) in
  `concat-doc/src/model/look.rs`; file form put/get (`"reveal"` key; old
  files load with default); wire `concat-api/src/wire.rs`
  `CaptionLook.reveal` with `#[serde(default)]`; mobile view serializes it
  back out.
- `concat-doc/src/commands/project.rs`: `reveal_effect(id, len)` builds
  `concat.caption-reveal` with `progress` keys `0 @ Tick::ZERO → 1 @
  Tick(len)` — **even split, labelled APPROXIMATE in the code comment: not
  speech-synced, Phase C replaces the keys**. `place_captions` pushes it on
  each new caption when `look.reveal`; `set_caption_look` re-keys an
  existing one per caption, adds a missing one, and removes it when
  restyled to a non-reveal look.
- `TextPreset.reveal: bool` from top-level `reveal = true` in preset.toml
  (default false). **31 presets got `reveal = true`** — all and only ids
  containing `karaoke` (11), `highlight` (12, incl. `rotate-highlight`),
  `one-word` (4), `word-by-word` (4). Verified by script + harness
  rule-check.
- `concat/src/studio/placing.rs` `add_title()`: after the title lands, a
  reveal preset gets the effect patched on via `UpdateClip` /
  `ItemPatch{effects}` with the same even-split keys. **Caveat: this is a
  second undo step** — the item id only exists after the add applies.
- `concat/src/panes/captions.rs` `caption_base()` now returns `(title,
  font, motion, reveal)`; all three call sites (transcription finish,
  script, SRT import) pass it into host `place_captions`, whose
  `caption_look` / `place_captions` in `concat-host/src/captions.rs` take a
  `reveal: bool`. API `CaptionsPlace` in `concat-api/src/lib.rs` passes
  `false` (no style choice there). `concat/src/studio/text.rs` restyle
  path now carries `look.reveal` forward instead of dropping it;
  `concat-import/src/look.rs` sets `reveal: false` (its format has no
  reveal to carry).

Tests: `concat-doc/tests/commands.rs`
`captions_with_reveal_carry_a_word_by_word_effect` (placed captions carry
the effect with keys `[(0, 0.0), (len_ticks, 1.0)]`, restyle-to-plain
removes it, restyle-to-reveal restores exactly one, re-keyed);
`concat-effects/src/catalogue.rs`
`caption_reveal_passes_carry_the_title_s_reveal_map` (package loads,
`progress` keyframed 0..1, `shader_passes_at` at 0.5 returns one pass with
`progress = 0.5`, `intensity = 1.0`, and the title's 2-word reveal map
(`gray == [0, 255]`); with `None` the pass has no map); `presets.rs`
`a_reveal_key_marks_a_preset_word_by_word`. Harness mirrors the reveal
field and asserts reveal ⟺ family membership.

Verification (coordinator re-ran): `cargo test -p concat-doc --lib` **84
passed, 0 failed**; `cargo test -p concat-effects` **79 passed, 0 failed**;
preset harness **PASS — 423/423 parsed, 0 failed, 0 unknown animation
names, reveal=true on 31 presets, 0 mismatches**; `cargo fmt --check`
clean on every touched crate; `cargo check -p concat-import` clean.
`cargo check -p concat-api` / `-p concat-host` (with `ORT_OFFLINE=1`):
blocked only by the pre-existing `concat-media` FFmpeg errors, zero
errors in any file Phase B touched. No ort 403 was hit.

**Did NOT land / honest gaps:** no `flatten.rs` export test —
`concat-export` cannot compile on this VM (same pre-existing
`concat-media` blocker); export-path coverage is the catalogue
`shader_passes_at` test (the function `passes_at` calls verbatim) plus the
confirmed reveal-map wiring. A GPU render check of the actual gating is
still untested — probes only cover the identity map. The `concat` crate
proper (`presets.rs`, `placing.rs`, `panes/captions.rs`, `studio/text.rs`)
was not compiled or tested (`cargo test -p concat` OOMs) — validated by
`rustfmt` parse + harness mirroring + review only. **CI must typecheck
them; the likeliest risk points are the `add_title` patch block and the
`caption_base` 4-tuple.** `concat-api` tests also couldn't run (same media
dep blocker).

## Phase C — true karaoke (LANDED in code, 28 Nov 2026 — live-run caveat)

The full chain is implemented and the timed keying is **proven by test**
(uneven word timings → uneven keys). What was **not** proven end-to-end on
this VM: a real whisper run producing timed words from audio —
`concat-speech` cannot compile here (pre-existing `concat-media` / FFmpeg
blocker), so no model ever ran. The whisper capture code is verified
against the vendored bindings and whisper-rs 0.16.0 registry source, but
**CI must run the speech tests / a real transcription before anyone claims
a live caption is speech-synced**. No fallback was needed — the build is
not broken anywhere compilable, and nothing was reverted.

Timing chain (exact). Time base everywhere: **seconds, relative to the
segment/stretch/cue start**. Word times start as whisper token `t0`/`t1`
(centiseconds, in the speech-reel time — the same base as the segment's own
timestamps), go through the same `SpeechReel::to_source`, are clamped into
the `on_speech`-drawn-in segment span, then made relative by subtracting
the segment start. Each hop divides by clip speed where applicable; the doc
layer converts seconds → `TickDur` for keys.

- `concat-speech/src/transcribe.rs`: new `WordTiming { text, start, end }`
  (serde camelCase) and `Segment.words: Vec<WordTiming>` with
  `#[serde(default)]` (old JSON reads back with none).
  `FullParams::set_token_timestamps(true)` enabled at the single
  `FullParams::new` site. New `word_timings()`: iterates tokens via
  `get_token(i)` / `token_data()` (already used by `made_up`), skips
  special tokens (`id >= eot`, same filter as `made_up`), groups BPE pieces
  into words (leading-space starts a word), returns empty on any
  missing/backwards/unreadable token time or on all-zero times (what
  untimed tokens report). `group_word_tokens()` is the pure, unit-tested
  grouping step. `keep_segment()` now takes the words and **drops them
  unless count and text match the final line exactly** (so an `unloop`
  rewrite never keys timings against other words) — fallback is the even
  split.
- `concat-api/src/message.rs`: `CaptionSegment.words: Vec<WordTiming>`
  (`#[serde(default)]`); `lib.rs` maps `Segment → CaptionSegment`
  (CaptionsDone) and `CaptionSegment → Heard` (place_captions).
- `concat-api/src/wire.rs`: `CaptionCue.words: Vec<WordTiming>`
  (`#[serde(default)]`) and the `PlaceCaptions` mapping fills
  `doc::Cue.word_timings`. No `contract.rs` change needed (schema derived).
- `concat-host/src/captions.rs`: `Heard.words: Vec<WordTiming>` (seconds
  from stretch start); `heard_cues()` converts to cue timings dividing by
  speed, dropping them when the count doesn't match the trimmed text's word
  count.
- `concat-doc/src/commands/mod.rs`: `Cue.word_timings: Vec<WordTiming>`
  (seconds from cue start; speed already divided out) plus doc-level
  `WordTiming`. `Cue` has no serde and no `Form` impl (only `CaptionLook`
  is Form-persisted), so there was no Form work — verified by grep.
- `concat-doc/src/commands/project.rs`: `reveal_keys_timed(len, starts)`
  (key `i/n` at the `i`th word's start; 0 at first tick, 1 at last;
  same-tick keys collapse to the later value), `timed_starts(cue, len)`
  (count-guard, clamped to the caption length, sorted),
  `reveal_effect_timed()`. `place_captions` uses timed keys when the cue
  carries usable timings, else the even split. Comments say exactly which
  case is which: timed = SPEECH-SYNCED, untimed = APPROXIMATE.
- `concat/src/panes/captions.rs`: transcribe path carries
  `segment.words` (÷ speed); script and SRT paths pass empty with a comment
  (never invent timings).

Deliberate limitation, documented in code: **`set_caption_look` restyle
still re-keys evenly** — a placed caption keeps no word timings, so a
restyle cannot re-key them. Fixing that would mean storing timings on the
item; needs a design decision, not just code.

Tests (all passing): doc
`captions_with_word_timings_key_progress_per_word` (words at 0.0/0.3/2.5 s
in a 4 s cue produce keys `(0,0.0), (0.3s, 1/3), (2.5s, 2/3), (4s, 1.0)`
— distinguishable from the even split — and the untimed cue in the same
run gets `(0,0.0), (2s,1.0)`); host
`timed_words_ride_with_their_cue_at_the_clips_speed` (timings divide by
speed; 2 timings vs 3 words → dropped); speech
`token_pieces_group_into_words_with_their_own_times`,
`a_piece_with_no_time_drops_the_words`,
`timings_that_no_longer_match_the_line_are_left_out`,
`an_old_segment_without_words_reads_back`.

Verification (coordinator re-ran): full `cargo test -p concat-doc` **305
passed, 0 failed** (84 lib + 62 commands + the rest); `cargo test
-p concat-effects` **79 passed, 0 failed**; preset harness PASS.
`cargo test -p concat-speech` / `cargo check -p concat-speech|concat-api|
concat-host` cannot run on this VM (ort-sys 403 + concat-media FFmpeg
errors in `encode.rs:1087–1089` — pre-existing). Compensating checks done
by the Phase C agent: `captions.rs` compiled standalone with `rustc`
against the freshly built real `concat-doc` rlib; `message.rs` + `wire.rs`
compiled clean in a throwaway `/tmp/wirecheck` crate (repo untouched).
`lib.rs`, `transcribe.rs`, `panes/captions.rs` still need CI's typecheck.

## CapCut parity audit (28 Nov 2026, read-only pass)

Inventory of what Concat already ships — the baseline the improvements
agent works from. Package counts are from `effect.toml` `kind` fields.

- **155 effect packages total: 28 transition, 25 audio, 45 effect,
  57 filter.** (Plus the `concat.caption-reveal` text effect from Phase B.)
- **Transitions (28) in 9 categories:** Basic 3 (Dissolve = cross-fade,
  Fade to Black, Fade to White), Dissolve 3 (Blur Dissolve, Film Burn,
  Mosaic), Slide 3 (Doors, Push, Slide), Wipe 7 (Blinds, Clock Wipe, Iris,
  Linear Wipe, Luma Wipe, Shape Wipe, Whip Pan), Zoom 2 (Zoom, Zoom Blur),
  Spin 3 (Cube, Spin, Swirl), Light 3 (Flash, Light Leak, Light Leak
  Flash), Glitch 3 (Glitch, Glitch Warp, RGB Split), Distort 1 (Ripple).
  Transition packages are WGSL: `kind = "transition"` + `[transition]`
  fallback/xfade/entry; shader entry `fn transition(uv, progress) ->
  vec4` sampling the from/to shots.
- **Filters (57) in 12 categories:** Cinematic 13, Everyday 10, Retro 7,
  Stylised 6, Color 4, Portrait 4, Scenery 4, Film 3, Black & White 2,
  Vibe 2, Adjust 1, Food 1.
- **Effects (45) in 14 categories:** Color 6, Flash 5, Shake 5, Stylize 5,
  Blur 4, Cutout 3, Distort 3, Film 3, Light 3, Split & Mirror 3, Retro 2,
  Basic 1, Glitch 1, Text 1.
- **Adjustments:** `concat.adjust` is the full manual colour panel —
  temperature/tint/saturation, exposure/brightness/contrast/highlights/
  shadows/whites/blacks, sharpen/fade/vignette, lift/gamma/gain wheels,
  luma/RGB curves — plus individual packages: exposure, contrast,
  saturation, vibrance, white-balance, curves, color-wheels, sharpen,
  bright, denoise.
- **Audio (25 packages):** reverb (echo, hall, room, stadium, cathedral,
  plate), voice (pitch, chipmunk, robot, telephone, megaphone, radio,
  whisper), tone (bass, treble, loudness, bright, deep, sweet), texture
  (lofi, vinyl, underwater, distorted), denoise, enhance-voice. Audio
  fade in/out fields exist on every sound item (`sound.fade_in` /
  `fade_out`, TickDur). No audio ducking found.
- **Speed: curves EXIST.** `TimeMap::Keyed` with `SpeedGraph` /
  `SpeedPoint` (position keys with curves; the drawn graph is what the
  speed pane shows) — CapCut-style speed ramping is already in the engine.
  Scalar speed also exists (`TimeMap::Linear`, voices kept at pitch when
  speed ≠ 1).
- **Keyframes:** params are `Animated` (keyframed); effect params with
  `animate = true`; motion keyframed; mask params (width/height/roundness)
  Animated.
- **Masks:** `MaskSource::Shape` — Linear, Mirror, Circle, Rectangle,
  Heart, Star — with modes Add/Subtract/Intersect/None. No AI/person mask
  (cutout is separate).
- **Blending:** Normal, Multiply, Screen, Add, Lighten, Darken (6 modes).
- **Chroma key:** `concat.chroma-key` + `concat.luma-key` +
  `concat.remove-black` exist. **Background removal:** `Cutout`
  (CutoutMode + Subject) with a model fetched on first use from the app's
  own release mirror — weights are NOT bundled.
- **Stickers/overlays:** the media-pane stickers page has ONE shelf:
  Shapes. ("stickers are shelves for another day".) CapCut import notes
  stickers as "no counterpart yet".
- **Gaps vs CapCut (feasible):** flip transition (none — cube is the 3D
  one), shake transition (shake exists as an effect only), heart/star wipe
  (check shape-wipe's shapes first). **Not feasible locally:** morph
  (needs optical flow), page curl (complex WGSL), cloud AI features
  (avatars, AI edit, cloud auto-reframe), licensed music library,
  animated sticker library/GIPHY (cloud/licensed), account/cloud sync,
  audio ducking (needs a sidechain in the export graph), AI/person masks.

## Parity improvements (done, 28 Nov 2026)

**Counts added: transitions +3 (28 → 31), filters +0, effects +0,
audio +0. Total packages 155 → 158.** New packages (all
`kind = "transition"`, each with `effect.toml` + `effect.wgsl` +
`fixtures.toml`):

- **`concat.flip`** (Spin, order 18) — the shot turns over like a single
  flat card, the next shot on its back, darkening as it passes edge-on.
  Deliberately distinct from Cube (a ray-traced box): one plane,
  perspective squash, back face reads the right way round. Param:
  `direction` enum Horizontal/Vertical.
- **`concat.shake-transition`** (Distort, order 19) — the join itself
  trembles: a fresh hash-based jolt re-dealt 14× per cut plus an 8% centre
  swell, peaking mid-cut, over a plain crossfade. Shake/Beat Shake/Prism
  Shake are effects on one shot; this shakes the cut between two. Param:
  `amount` 0–100%, default 50.
- **`concat.diagonal-wipe`** (Wipe, order 22) — a line sweeps corner to
  corner, next shot behind it. Linear Wipe only travels straight
  across/down; this covers all 4 diagonals, mirroring Linear Wipe's
  pixel-measured softness. Params: `direction` enum (4 corners),
  `softness` 0–100%, default 20. `xfade = "wipetl"`.

Why only these three (filters/effects/audio: none): retro/VHS, glitch,
neon, light leak, blur, sharpen, vintage film, B&W, cinematic, warm/cool
grades, dream/glow are all already covered — adding lookalikes would be
padding. Rejected candidates: tilt-shift (blur family covered), anaglyph
(near-duplicate of chromatic-aberration/RGB-split), double exposure
(needs a second input; a single-input fake would be dishonest),
wave-distort transition (not a verified CapCut staple; ripple covers the
distort slot), diamond wipe (a 4th shape-wipe variant — padding).
Shape-wipe already has Circle/Heart/Star; fade-black/white already cover
dip-to-color.

Skipped, with reasons: Morph (needs optical flow), Page curl (complex
WGSL), cloud AI (avatars, AI edit, cloud auto-reframe), licensed music
library, animated sticker library/GIPHY, account/cloud sync (need cloud
services/assets), audio ducking (needs a sidechain in the export graph),
AI/person masks (need a segmentation model path).

UI surfacing — verified by code trace, no edit needed: new packages appear
automatically. `studio/keyframes.rs:1796–1804` builds the Transitions
shelf with `shelves(SHELF_KINDS[3], …, |_| true)`; `shelves()`
(`studio.rs:1606`) iterates `Catalogue::builtin().of_kind(kind)` and
groups by the manifest `category` — no package is named in code. Flip
lands under Spin, Shake under Distort, Diagonal Wipe under Wipe. Knobs
are equally automatic: `transition_knobs()` (`keyframes.rs:1046`)
renders manifest params generically, and `apply_transition(id)`
(`studio/placing.rs:651`) is id-driven from the shelf entry.

**xfade wiring gap — FOUND by the parity agent, FIXED by the
coordinator:** `TransitionShader::pass` hardcoded `xfade: None`
(`shader.rs:1851`), so the manifest's load-validated `[transition]
xfade` never reached any pass, and the CPU reference declined every
transition's combine. The fix threads it through:
`TransitionShader` gains an `xfade: Option<String>` field, set in
`compile()` from `manifest.transition.xfade`, carried in `pass()`. The
consumer (`concat-render/src/reference.rs:46`) already used
`pass.xfade` → `transitions::combine(...)`, so this restores the designed
wiring for all 31 transitions. The catalogue test now asserts the pass
carries the manifest value (diagonal-wipe → `Some("wipetl")`,
flip/shake → `None`).

**Bundled cards missing (follow-up for a GPU machine / CI):**
`every_built_in_picture_package_ships_a_card` in the `concat` crate
requires `src/crates/concat/cards/<id>.jpg` per visual package (129 exist
for 129 prior visual packages). The 3 new packages have none — cards are
drawn by running the app once on a GPU machine, then
`scripts/bundle-cards.sh` (or `concat-cli preview … --effect <id>` per
package). `concat-cli` cannot build on this VM (depends on
`concat-media`, the FFmpeg blocker). Until then the shelf shows the
placeholder sparkle and that CI test fails.

Verification (coordinator re-ran): `cargo fmt --check -p concat-effects`
clean; `cargo test -p concat-effects` **80 passed, 0 failed** (79 + the
new `catalogue::tests::parity_transitions_load_and_pass`, which pins 31
transitions / 158 packages and proves `transition_pass` returns a pass at
progress 0.0/0.4/1.0); `cargo test -p concat-doc --lib` **84 passed, 0
failed**; preset harness PASS (unaffected). **GPU render check:**
`CONCAT_REQUIRE_GPU=1 cargo test -p concat-render --lib
every_package_probe_holds` **1 passed** — renders every built-in
package's probes on the software adapter. It caught two real bugs during
development (WGSL `throw` is a reserved keyword; a diagonal-wipe probe
assumed the middle pixel is uv (0.5, 0.5) on an 8×8 render — it is
(0.5625, 0.5625)), so the pass is genuine. Transitions don't go through
`shader_passes_at` (that is the per-clip effect path); export calls
`Catalogue::transition_pass` (`concat-export/src/lib.rs:3237, 3416`) —
that is what the test proves. No preview/export rendering beyond the
probe suite was claimed.

## UI — auto-open animation section + all links removed (done, 28 Nov 2026)

### Auto-open Caption Animation section

Mechanism reused (no new one invented): the existing library jump —
`Studio.inspector_jump: (token, tab, section)` (`studio.rs:1183`),
published in `studio/publish.rs:481-484` to `Editor.inspector-jump-*`,
consumed by `ConfigPane.jump()` (`ui/workspace/config-pane.slint`,
`changed jump-token`). `jump()` gained a `"Text"` tab branch (tab = 0)
and an `"Animate"` section branch (section 1 on the Text tab).

- **Trigger (a) — captions generated:** `panes/captions.rs`
  `place_and_reveal()` replaces the bare `studio.apply(...)` at all three
  placement sites (transcribe Finished, script, SRT import). It snapshots
  caption lanes, applies the batch, then selects the first caption on the
  newly appeared caption lane and sets
  `inspector_jump = (token+1, "Text", "Animate")`. No captions placed → no
  selection, no jump.
- **Trigger (b) — caption selected:** a caption is a Title on a lane whose
  `lane.captions.is_some()`. Pure helpers in `panes/captions.rs`
  (`caption_lanes()`, `is_caption()`, `first_caption_on()`,
  `caption_jump()`) return `("Text","Animate")` only for a caption
  different from the last one opened on. `Studio::note_caption_selection()`
  (`studio/placing.rs`) + `Studio.animate_jump_selection` field
  (`studio.rs:1187`) dedup — working in a caption's Text tab does NOT snap
  back to Animate on every callback; only a changed selection re-opens it.
  Wired at every funnel where selection can change: the `handler!` macro
  (`lib.rs:888`), the native-menu tail (`lib.rs:2801`), and the end of
  `Studio::shortcut()` (`studio/keyboard.rs:83`).
- **Verification (honest):** `cargo fmt --check -p concat` exit 0
  (coordinator re-ran). New test
  `panes::captions::tests::selecting_a_caption_asks_for_its_animate_page`
  added — **NOT runnable on this VM** (`cargo test -p concat` fails to
  compile at the ort-sys build script, 403 from cdn.pyke.io — the
  pre-existing env blocker). Job 1 is **code-traced, not runtime-tested**:
  trigger → `inspector_jump` → publish → `changed jump-token` → `jump()`
  → `pick-section` → `showing == "Animate"` → `AnimatePanel`
  (`config-pane.slint:825`). **CI must run the test.**
- **Not covered:** the phone editor's `clip-animate` sheet
  (`ui/phone/editor.slint:1567`) — its sheet state is Slint-local with no
  Rust jump mechanism; follow-up if wanted.

### All UI links removed

Removed (file + label + destination):

1. `ui/start.slint` — "Documentation" →
   `https://concat.standalones.org/guides/`
2. `ui/start.slint` — "GitHub" → `https://github.com/jub0t/Concat`
3. `ui/start.slint` — "Discord" → `https://discord.gg/DVuPfpXfqP`
4. `ui/start.slint` — "Report a problem" →
   `https://concat.standalones.org/guides/report-a-problem/`
5. `ui/start.slint` — "Cupcat Hub" NewsCard (website card) →
   `https://concatapp.com/` (both WideHome and NarrowHome instances;
   `NewsCard` + `Glow` components deleted)
6. `ui/start.slint` — release-notes link (dead in Slint — `TextLink`
   component defined but never instantiated; component deleted) →
   `https://github.com/jub0t/Concat/releases/tag/v{version}`
7. `ui/dialogs/settings.slint` — model row "Download in browser" → the
   model's first source URL (via `model_sources()`)

Supporting removals: `Links` global now holds only the internal "Keyboard
shortcuts" line (opens Settings, kept as internal navigation);
`panes/start.rs` `SITE`/`HOME`/`REPOSITORY` consts, `link()`, the URL
branch of `StartMsg::Link`, and the `every_link_has_an_address` test;
`SettingsMsg::ModelOpenLink` variant + arm (`panes/settings.rs`);
`platform::open_link()` (`platform.rs`); `app.on_model_open_link`
(`lib.rs`); `model-open-link`/`open-link` callbacks and forwarding in
`app.slint` + `dialogs/settings.slint`.

**Load-bearing case:** the "Download in browser" button was the workaround
for a failed model download on a network that lets the browser through —
there is no local action that replaces fetching the file from its source,
so the button is removed outright. What remains: in-app Download (retry)
and "Choose file" (hand over a file fetched elsewhere). Model-download
URLs themselves are untouched (still used by the downloader).

**Kept (not links):** internal navigation (tabs/panels/shortcuts); local
folder actions (`platform::reveal`, "Show the log", folder pickers,
`LinkButton` in the new-project sheet); updater network fetch + install
(Settings › Version, no links on that page); About-page system info (local
copy/show-log). The `opener` crate stays for `reveal`. Issue-number URLs
in code comments are plain non-clickable text, untouched.

**Leftover — DONE by the coordinator (locale sweep, 28 Nov 2026):** the 6
unreferenced keys (`start.couldNotOpenLink`, `start.documentation`,
`start.onTheWeb`, `start.onTheWebNote`, `start.reportProblem`,
`settings.downloadInBrowser`) were removed from all 27 locale files
(162 keys total, line-based removal; every file re-validated as JSON
afterwards). Zero references remain in code or locales. Verified first
that no code referenced them.

Verification (coordinator re-ran): `cargo fmt --check -p concat` exit 0;
greps confirm zero remaining `open_link` / `ModelOpenLink` /
`model-open-link` / `open-link` / `REPOSITORY` / `concatapp.com` /
`discord.gg` references in `src/crates/concat/src/` and
`src/crates/concat/ui/`, and zero remaining link text
(Documentation/GitHub/Discord/Cupcat Hub/Download in browser) in
`start.slint` / `settings.slint`.

## Caption style picks now reach the lane + dedicated Captions panel (done, 29 Nov 2026)

**The bug (user-reported 29 Nov):** picking a caption style showed the
style but no animation. Cause: the dialog's pick only saved the
preference (`lib.rs`, `CaptionStyles on_picked`); the preset's animation
and reveal were read only at generation time (`caption_base()`), so
captions laid down first never took a later pick. A second gap: the
batch restyle in `studio/text.rs` (`commit_now`) rebuilt the lane look
with the OLD motion instead of the picked preset's.

**Fix (gap A):**
- `panes/captions.rs`: `restyle_caption_lanes_to_preset()` — reads the
  picked preset through `caption_base()` (so its font installs in the
  same undo step) and restyles every caption lane with the preset's
  style, animation and reveal, keeping each lane's `offset_y`, via
  `Command::SetCaptionLook`. Called from `on_picked` after the
  preference save. No caption lanes yet → nothing (the preference alone
  is enough; the next generation takes it).
- `studio/text.rs` (`commit_now` lane-follow block): the restyled look
  now takes motion/reveal from the picked template (excluding
  "default"), falling back to the lane's own when no template is picked,
  and the push guard compares the whole look (`next != *look`) so a
  motion-only change is not skipped. Known interaction: a manual motion
  picked on the Animations tab is reset to the picked template's motion
  by the next batch title restyle (knob edit); re-picking the motion
  restores it.

**Fix (gap B) — dedicated Captions panel, NOT the clip AnimatePanel:**
the clip AnimatePanel (`clip-inspector.slint`) is untouched; it stays the
clip/visual motion panel. The Library Captions page (tab 9) now has a
`CaptionsPanel` under the generation form (`ui/workspace/media-pane.slint`),
with three tabs:
- **Templates** — the 483 presets as cards (`PresetGrid` on
  `CaptionStyles.matches`); a pick calls `CaptionStyles.picked`, so gap
  A restyles the lanes.
- **Style** — the existing `TextPanel` for the selected caption (guarded
  to a selected title; otherwise "Select a clip on the timeline first"),
  its nine callbacks forwarded `MediaPane` → `seat.slint` → the existing
  `Editor.clip-*` callbacks. No new editor plumbing.
- **Animations** — In/Out/Loop `MotionPicker` tiles (the same Move/Cycle
  vocabulary) bound to the lane look's motion, plus a word-by-word reveal
  `SwitchRow` bound to the lane look's reveal, plus the library below.
  Picking writes via `Command::SetCaptionLook` (title/offset_y kept).
  Plumbing: a `CaptionAnimation` global (`ui/dialogs/captions.slint`),
  published in `studio/keyframes.rs` (`publish_chrome`, next to the
  caption-styles sync) from the first caption lane's look, and three
  `Studio` methods in `studio/inspector.rs` (`set_caption_motion`,
  `set_caption_reveal`, `apply_caption_animation`) wired in `lib.rs`.
  New i18n key `captions.wordByWord` added to all 27 locale files
  (`scripts/locales.py --check` exit 0, 0 missing, 0 stale).

**Animation library — 56 named combos** (`panes/captions.rs`,
`CAPTION_ANIMATIONS`; surfaced as rows in the Animations tab, each with
its family tag; the row matching the lane's combo is highlighted via
`library-current`). Each entry is enter + exit + loop + reveal; every
name and every combo is distinct (verified by script). Count by family:
Glow 6, Word by Word 6, Flow 6, Glitch 6, Premium 6, Pop 5, Bounce 5,
Slide 5, Zoom 5, Spin 3, Fade 3 = 56. Picking a row applies ONLY its
motion + reveal to the lane (style/title/place untouched). Motion
lengths are the pickers' own defaults (0.5s in/out, 1.0s lap).
- Glow is the neon-outline look on gentle entrances and a pulse — the
  name is honest: there is NO blur in the renderer, so no entry claims
  one (the closest is "Soft Fade", a fade, never "Blur In").
- Glitch is jitter/flicker only — no RGB-split exists in the engine.
- Premium is a category label only — no paywall, no gating.
- Skipped, not faked: Blur, Evaporate, Particle, Handwriting and Color
  Shift — none of them can be built from the Move/Cycle vocabulary, so
  no entry pretends to be one.

**Verification (29 Nov):** `cargo fmt --check -p concat` exit 0 (run
below); `scripts/locales.py --check` exit 0; library count/distinctness
checked by script (56 entries, 56 distinct names, 56 distinct combos);
preset harness re-run, 483/483 parse. NOT verified on this VM: the full
`cargo test -p concat` (OOM at ~6 GB) and a live app run — CI must
typecheck the new Slint/Rust wiring via the GitHub build.

## Push plan (parent handles — coordinator does NOT push)

- Target: fork under **muhammadrehanasghar786-arch** (the OLD account —
  user ordered: use the old account, do NOT wait for promptcrate linking),
  branch `cupcat-rename-anim`, via the connector API. Read
  `/opt/hatch/connectors/github/references/snapshot-push.md` before pushing
  — 648 files, follow its snapshot rules.
- Status (28 Nov 2026): forking jub0t/Concat via the connector as the old
  account FAILED 403 "Resource not accessible by integration" — the Muse
  GitHub App is not installed on that account yet. The user is installing
  the App now; the parent retries the fork once he confirms.
- Fallback if the API fork still fails: the proven browser route to the
  promptcrate fork (browser signed in as promptcrate) — parent handles it.
- Push only when verification is green and the coordinator has reported
  back. No push, no tags from this session.

## What CI must verify

- `cargo check -p concat-api` (wire.rs `motion()` shadowing fix + fold-in
  string changes — uncompiled on this VM), plus `-p concat-host`,
  `-p concat-mobile`, `-p concat` (blocked here by the ort-sys 403 and the
  concat-media / FFmpeg mismatch — both pre-existing env issues).
- Full `cargo test -p concat` (OOMs on this 6 GB VM; CI has the memory).
- A render check of the stamped covers is NOT part of this branch (no cover
  changes here), but the preset harness render caveats above
  (`outline-only-white` alpha, `bold-impact-red`, `tiktok-style-tight`
  tracking) deserve one look in the app.

## Full preset list

### shipped + redesign originals (61 presets, orders 0–69)
- `default` — Title (order 0) · animated
- `concat.poster` — Poster (order 1) · animated
- `concat.bold-caption` — Bold caption (order 2) · animated
- `concat.comic` — Comic (order 3) · animated
- `concat.editorial` — Editorial (order 4) · animated
- `concat.retro` — Retro (order 5) · animated
- `concat.tech` — Tech (order 6) · animated
- `concat.block` — Block (order 7) · animated
- `concat.marker` — Marker (order 8) · animated
- `concat.impact` — Impact (order 9) · animated
- `concat.fashion` — Fashion (order 10) · animated
- `concat.pixel` — Pixel (order 11) · animated
- `concat.lower-third` — Lower third (order 12) · animated
- `concat.western` — Western (order 13) · animated
- `concat.diner` — Diner (order 14) · animated
- `concat.stencil` — Stencil (order 15) · animated
- `concat.cartoon` — Cartoon (order 16) · animated
- `concat.handwritten` — Handwritten (order 17) · animated
- `concat.code` — Code (order 18) · animated
- `concat.mission` — Mission (order 19) · animated
- `concat.clean` — Clean (order 20) · animated
- `concat.candy` — Candy (order 21) · animated
- `concat.atomic` — Atomic (order 22) · animated
- `concat.blackletter` — Blackletter (order 23) · animated
- `concat.zoo` — Zoo (order 24) · animated
- `concat.hairline` — Hairline (order 25) · animated
- `concat.scribble` — Scribble (order 26) · animated
- `concat.mystery` — Mystery (order 27) · animated
- `concat.friendly` — Friendly (order 28) · animated
- `concat.notes` — Notes (order 29) · animated
- `concat.japanese` — Japanese (order 30) · animated
- `concat.hebrew` — Hebrew (order 31) · animated
- `concat.chinese` — Chinese (order 32) · animated
- `concat.chinese-traditional` — Chinese (Traditional) (order 33) · animated
- `concat.korean` — Korean (order 34) · animated
- `concat.karaoke-pop` — Karaoke Pop (order 35) · animated · reveal
- `concat.word-pop` — Word Pop (order 36) · animated
- `concat.bounce` — Bounce (order 37) · animated
- `concat.typewriter` — Typewriter (order 38) · static
- `concat.neon-glow` — Neon Glow (order 39) · animated
- `concat.arabic` — Arabic (order 40) · animated
- `concat.persian` — Persian (order 41) · animated
- `concat.urdu` — Urdu (order 42) · animated
- `concat.highlight` — Highlight (order 43) · animated · reveal
- `concat.bold-pop` — Bold Pop (order 44) · animated
- `concat.wave` — Wave (order 45) · animated
- `concat.hormozi-pill` — Hormozi Pill (order 46) · animated
- `concat.mrbeast-bold` — MrBeast Bold (order 47) · animated
- `concat.karaoke-highlight` — Karaoke Highlight (order 48) · animated · reveal
- `concat.keyword-colour` — Keyword Colour (order 49) · animated
- `concat.hindi` — Hindi (order 50) · animated
- `concat.bengali` — Bengali (order 51) · animated
- `concat.thai` — Thai (order 52) · animated
- `concat.clean-minimal` — Clean Minimal (order 53) · animated
- `concat.emphasis-supersize` — Emphasis Supersize (order 54) · animated
- `concat.vietnamese` — Vietnamese (order 60) · animated
- `concat.russian` — Russian (order 61) · animated
- `concat.ukrainian` — Ukrainian (order 62) · animated
- `concat.greek` — Greek (order 63) · animated
- `concat.slide-up` — Slide Up (order 64) · animated
- `concat.spin-in` — Spin In (order 65) · animated

### wave 1: ClipUtils/neon/CapCut-ext/Captions.ai-ext (90 presets, orders 70–159)
- `concat.highlight-cyan` — Highlight Cyan (order 70) · animated · reveal
- `concat.highlight-lime` — Highlight Lime (order 71) · animated · reveal
- `concat.highlight-top` — Highlight Top (order 72) · animated · reveal
- `concat.highlight-bold` — Highlight Bold (order 73) · animated · reveal
- `concat.box-blue` — Box Blue (order 74) · animated
- `concat.box-red` — Box Red (order 75) · animated
- `concat.box-black` — Box Black (order 76) · animated
- `concat.box-yellow` — Box Yellow (order 77) · animated
- `concat.box-outline` — Box Outline (order 78) · animated
- `concat.one-word-anton` — One Word Anton (order 79) · animated · reveal
- `concat.one-word-montserrat` — One Word Montserrat (order 80) · animated · reveal
- `concat.one-word-bangers` — One Word Bangers (order 81) · animated · reveal
- `concat.one-word-bebas` — One Word Bebas (order 82) · animated · reveal
- `concat.word-by-word-inter` — Word by Word Inter (order 83) · animated · reveal
- `concat.word-by-word-anton` — Word by Word Anton (order 84) · animated · reveal
- `concat.word-by-word-mono` — Word by Word Mono (order 85) · animated · reveal
- `concat.word-by-word-script` — Word by Word Script (order 86) · animated · reveal
- `concat.clean-bold` — Clean Bold (order 87) · animated
- `concat.clean-italic` — Clean Italic (order 88) · animated
- `concat.clean-top` — Clean Top (order 89) · animated
- `concat.clean-mono` — Clean Mono (order 90) · animated
- `concat.pill-blue` — Pill Blue (order 91) · animated
- `concat.pill-dark` — Pill Dark (order 92) · animated
- `concat.pill-outline` — Pill Outline (order 93) · animated
- `concat.pill-green` — Pill Green (order 94) · animated
- `concat.underline-white` — Underline White (order 95) · animated
- `concat.underline-yellow` — Underline Yellow (order 96) · animated
- `concat.underline-cyan` — Underline Cyan (order 97) · animated
- `concat.underline-red` — Underline Red (order 98) · animated
- `concat.underline-green` — Underline Green (order 99) · animated
- `concat.rainbow-bold` — Rainbow Bold (order 100) · animated
- `concat.rainbow-pastel` — Rainbow Pastel (order 101) · animated
- `concat.rainbow-dark` — Rainbow Dark (order 102) · animated
- `concat.neon-outline-cyan` — Neon Outline Cyan (order 103) · animated
- `concat.neon-outline-magenta` — Neon Outline Magenta (order 104) · animated
- `concat.neon-outline-lime` — Neon Outline Lime (order 105) · animated
- `concat.neon-outline-orange` — Neon Outline Orange (order 106) · animated
- `concat.neon-outline-purple` — Neon Outline Purple (order 107) · animated
- `concat.neon-outline-blue` — Neon Outline Blue (order 108) · animated
- `concat.neon-plate-cyan` — Neon Plate Cyan (order 109) · animated
- `concat.neon-plate-magenta` — Neon Plate Magenta (order 110) · animated
- `concat.neon-plate-lime` — Neon Plate Lime (order 111) · animated
- `concat.neon-plate-orange` — Neon Plate Orange (order 112) · animated
- `concat.neon-plate-purple` — Neon Plate Purple (order 113) · animated
- `concat.neon-plate-blue` — Neon Plate Blue (order 114) · animated
- `concat.neon-outline-xl` — Neon Outline XL (order 115) · animated
- `concat.neon-outline-mono` — Neon Outline Mono (order 116) · animated
- `concat.neon-outline-script` — Neon Outline Script (order 117) · animated
- `concat.pop-red` — Pop Red (order 118) · animated
- `concat.pop-green` — Pop Green (order 119) · animated
- `concat.pop-purple` — Pop Purple (order 120) · animated
- `concat.bounce-white` — Bounce White (order 121) · animated
- `concat.bounce-outline` — Bounce Outline (order 122) · animated
- `concat.typewriter-green` — Typewriter Green (order 123) · static
- `concat.typewriter-amber` — Typewriter Amber (order 124) · static
- `concat.typewriter-paper` — Typewriter Paper (order 125) · static
- `concat.wave-blue` — Wave Blue (order 126) · animated
- `concat.bold-pop-red` — Bold Pop Red (order 127) · animated
- `concat.bold-pop-yellow` — Bold Pop Yellow (order 128) · animated
- `concat.highlight-plate-blue` — Highlight Plate Blue (order 129) · animated · reveal
- `concat.highlight-plate-pink` — Highlight Plate Pink (order 130) · animated · reveal
- `concat.highlight-plate-black` — Highlight Plate Black (order 131) · animated · reveal
- `concat.hormozi-blue` — Hormozi Blue (order 132) · animated
- `concat.hormozi-black` — Hormozi Black (order 133) · animated
- `concat.hormozi-yellow` — Hormozi Yellow (order 134) · animated
- `concat.mrbeast-white` — MrBeast White (order 135) · animated
- `concat.karaoke-highlight-cyan` — Karaoke Highlight Cyan (order 136) · animated · reveal
- `concat.karaoke-highlight-pink` — Karaoke Highlight Pink (order 137) · animated · reveal
- `concat.keyword-green` — Keyword Green (order 138) · animated
- `concat.keyword-red` — Keyword Red (order 139) · animated
- `concat.keyword-yellow` — Keyword Yellow (order 140) · animated
- `concat.emphasis-cyan` — Emphasis Cyan (order 141) · animated
- `concat.lower-third-centre` — Lower Third Centre (order 142) · animated
- `concat.lower-third-right` — Lower Third Right (order 143) · animated
- `concat.top-banner-red` — Top Banner Red (order 144) · animated
- `concat.top-banner-dark` — Top Banner Dark (order 145) · animated
- `concat.centre-punch-small` — Centre Punch Small (order 146) · animated
- `concat.centre-punch-huge` — Centre Punch Huge (order 147) · animated
- `concat.news-lower-third` — News Lower Third (order 148) · animated
- `concat.news-ticker` — News Ticker (order 149) · animated
- `concat.cinema-serif` — Cinema Serif (order 150) · animated
- `concat.cinema-letterbox` — Cinema Letterbox (order 151) · animated
- `concat.retro-serif` — Retro Serif (order 152) · animated
- `concat.retro-vintage` — Retro Vintage (order 153) · animated
- `concat.comic-bold` — Comic Bold (order 154) · animated
- `concat.comic-outline` — Comic Outline (order 155) · animated
- `concat.elegant-serif` — Elegant Serif (order 156) · animated
- `concat.elegant-serif-gold` — Elegant Serif Gold (order 157) · animated
- `concat.sport-scorebug` — Sport Scorebug (order 158) · animated
- `concat.sport-bold` — Sport Bold (order 159) · animated

### wave 2: Captions.ai expansion (22 presets, orders 160–181)
- `concat.karaoke-highlight-yellow` — Karaoke Highlight Yellow (order 160) · animated · reveal
- `concat.karaoke-highlight-green` — Karaoke Highlight Green (order 161) · animated · reveal
- `concat.karaoke-highlight-magenta` — Karaoke Highlight Magenta (order 162) · animated · reveal
- `concat.karaoke-highlight-white` — Karaoke Highlight White (order 163) · animated · reveal
- `concat.sentence-pop-anton` — Sentence Pop Anton (order 164) · animated
- `concat.sentence-pop-inter` — Sentence Pop Inter (order 165) · animated
- `concat.sentence-pop-bangers` — Sentence Pop Bangers (order 166) · animated
- `concat.sentence-pop-mono` — Sentence Pop Mono (order 167) · animated
- `concat.bounce-blue` — Bounce Blue (order 168) · animated
- `concat.bounce-pink` — Bounce Pink (order 169) · animated
- `concat.bounce-green` — Bounce Green (order 170) · animated
- `concat.bounce-outline-yellow` — Bounce Outline Yellow (order 171) · animated
- `concat.speaker-blue-yellow` — Speaker Blue Yellow (order 172) · animated
- `concat.speaker-pink-cyan` — Speaker Pink Cyan (order 173) · animated
- `concat.speaker-green-white` — Speaker Green White (order 174) · animated
- `concat.speaker-orange-purple` — Speaker Orange Purple (order 175) · animated
- `concat.emphasis-yellow` — Emphasis Yellow (order 176) · animated
- `concat.emphasis-green` — Emphasis Green (order 177) · animated
- `concat.emphasis-pink` — Emphasis Pink (order 178) · animated
- `concat.emphasis-white-dark` — Emphasis White Dark (order 179) · animated
- `concat.neon-white-cyan` — Neon White Cyan (order 180) · animated
- `concat.neon-amber-warm` — Neon Amber Warm (order 181) · animated

### wave 3: researched catalog (50 presets, orders 182–231)
- `concat.lava-gradient-ember` — Lava Gradient Ember (order 182) · animated
- `concat.lava-gradient-inferno` — Lava Gradient Inferno (order 183) · animated
- `concat.lava-gradient-ash` — Lava Gradient Ash (order 184) · animated
- `concat.normal-classic` — Normal Classic (order 185) · animated
- `concat.normal-centre` — Normal Centre (order 186) · animated
- `concat.subtitle-cream` — Subtitle Cream (order 187) · animated
- `concat.subtitle-outline` — Subtitle Outline (order 188) · animated
- `concat.beast-brutal` — Beast Brutal (order 189) · animated
- `concat.karaoke-amber` — Karaoke Amber (order 190) · animated · reveal
- `concat.pill-coral` — Pill Coral (order 191) · animated
- `concat.typewriter-cyan` — Typewriter Cyan (order 192) · static
- `concat.bounce-coral` — Bounce Coral (order 193) · animated
- `concat.classic-white-serif` — Classic White Serif (order 194) · animated
- `concat.classic-white-small` — Classic White Small (order 195) · animated
- `concat.bold-impact-red` — Bold Impact Red (order 196) · animated
- `concat.bold-impact-outline` — Bold Impact Outline (order 197) · animated
- `concat.highlight-word-lime` — Highlight Word Lime (order 198) · animated · reveal
- `concat.youtube-style-red` — YouTube Style Red (order 199) · animated
- `concat.youtube-style-dark` — YouTube Style Dark (order 200) · animated
- `concat.tiktok-style-tight` — TikTok Style Tight (order 201) · animated
- `concat.gradient-sunset` — Gradient Sunset (order 202) · animated
- `concat.gradient-ocean` — Gradient Ocean (order 203) · animated
- `concat.outline-only-white` — Outline Only White (order 204) · animated
- `concat.minimal-grey` — Minimal Grey (order 205) · animated
- `concat.stomp-heavy` — Stomp Heavy (order 206) · animated
- `concat.stamp-plate` — Stamp Plate (order 207) · animated
- `concat.glitch-rgb` — Glitch RGB (order 208) · animated
- `concat.shake-impact` — Shake Impact (order 209) · animated
- `concat.flip-clock` — Flip Clock (order 210) · animated
- `concat.rotate-highlight` — Rotate Highlight (order 211) · animated · reveal
- `concat.tiktok-bounce-magenta` — TikTok Bounce Magenta (order 212) · animated
- `concat.hormozi-classic` — Hormozi Classic (order 213) · animated
- `concat.cinematic-muted` — Cinematic Muted (order 214) · animated
- `concat.pastel-pop-pink` — Pastel Pop Pink (order 215) · animated
- `concat.pastel-pop-mint` — Pastel Pop Mint (order 216) · animated
- `concat.gradient-bold-ocean` — Gradient Bold Ocean (order 217) · animated
- `concat.spotlight-stage` — Spotlight Stage (order 218) · animated
- `concat.butter-soft` — Butter Soft (order 219) · animated
- `concat.karaoke-fill-scale` — Karaoke Fill Scale (order 220) · animated · reveal
- `concat.scale-pulse-big` — Scale Pulse Big (order 221) · animated
- `concat.bubble-badge-pink` — Bubble Badge Pink (order 222) · animated
- `concat.bubble-badge-teal` — Bubble Badge Teal (order 223) · animated
- `concat.banner-ribbon-red` — Banner Ribbon Red (order 224) · animated
- `concat.box-frame-red` — Box Frame Red (order 225) · animated
- `concat.handwritten-lobster` — Handwritten Lobster (order 226) · animated
- `concat.handwritten-brush` — Handwritten Brush (order 227) · animated
- `concat.bold-block-huge` — Bold Block Huge (order 228) · animated
- `concat.subscribe-red` — Subscribe Red (order 229) · animated
- `concat.metallic-chrome` — Metallic Chrome (order 230) · animated
- `concat.pop-art-dots` — Pop Art Dots (order 231) · animated

### CapCut catalog A+B+E (100 presets, orders 232–331)
- `concat.classic-white-bold` — Classic White Bold (order 232) · animated
- `concat.classic-white-centre` — Classic White Centre (order 233) · animated
- `concat.bold-impact-yellow` — Bold Impact Yellow (order 234) · animated
- `concat.bold-impact-blue` — Bold Impact Blue (order 235) · animated
- `concat.highlight-word-pink` — Highlight Word Pink (order 236) · animated · reveal
- `concat.highlight-word-cyan` — Highlight Word Cyan (order 237) · animated · reveal
- `concat.karaoke-blue` — Karaoke Blue (order 238) · animated · reveal
- `concat.boxed-white` — Boxed White (order 239) · animated
- `concat.boxed-green` — Boxed Green (order 240) · animated
- `concat.minimal-white` — Minimal White (order 241) · animated
- `concat.minimal-centre` — Minimal Centre (order 242) · animated
- `concat.youtube-style-light` — YouTube Style Light (order 243) · animated
- `concat.tiktok-style-yellow` — TikTok Style Yellow (order 244) · animated
- `concat.tiktok-style-centre` — TikTok Style Centre (order 245) · animated
- `concat.gradient-purple-pink` — Gradient Purple Pink (order 246) · animated
- `concat.gradient-fire` — Gradient Fire (order 247) · animated
- `concat.outline-only-yellow` — Outline Only Yellow (order 248) · animated
- `concat.outline-only-cyan` — Outline Only Cyan (order 249) · animated
- `concat.bubble-badge-yellow` — Bubble Badge Yellow (order 250) · animated
- `concat.bubble-badge-purple` — Bubble Badge Purple (order 251) · animated
- `concat.bubble-badge-white` — Bubble Badge White (order 252) · animated
- `concat.banner-ribbon-blue` — Banner Ribbon Blue (order 253) · animated
- `concat.banner-ribbon-gold` — Banner Ribbon Gold (order 254) · animated
- `concat.box-frame-blue` — Box Frame Blue (order 255) · animated
- `concat.box-frame-gold` — Box Frame Gold (order 256) · animated
- `concat.neon-outline-green` — Neon Outline Green (order 257) · animated
- `concat.neon-outline-pink` — Neon Outline Pink (order 258) · animated
- `concat.handwritten-pacifico` — Handwritten Pacifico (order 259) · animated
- `concat.handwritten-ink` — Handwritten Ink (order 260) · animated
- `concat.bold-block-white` — Bold Block White (order 261) · animated
- `concat.bold-block-red` — Bold Block Red (order 262) · animated
- `concat.bold-block-outline` — Bold Block Outline (order 263) · animated
- `concat.lower-third-gold` — Lower Third Gold (order 264) · animated
- `concat.lower-third-dark` — Lower Third Dark (order 265) · animated
- `concat.price-tag-red` — Price Tag Red (order 266) · animated
- `concat.price-tag-yellow` — Price Tag Yellow (order 267) · animated
- `concat.sale-sticker` — Sale Sticker (order 268) · animated
- `concat.subscribe-white` — Subscribe White (order 269) · animated
- `concat.follow-button-blue` — Follow Button Blue (order 270) · animated
- `concat.clean-sans-light` — Clean Sans Light (order 271) · animated
- `concat.minimal-bold-small` — Minimal Bold Small (order 272) · animated
- `concat.retro-sunset` — Retro Sunset (order 273) · animated
- `concat.vintage-cream` — Vintage Cream (order 274) · animated
- `concat.3d-block-deep` — 3D Block Deep (order 275) · animated
- `concat.3d-block-red` — 3D Block Red (order 276) · animated
- `concat.gradient-fill-mint` — Gradient Fill Mint (order 277) · animated
- `concat.gradient-fill-rose` — Gradient Fill Rose (order 278) · animated
- `concat.outline-only-green` — Outline Only Green (order 279) · animated
- `concat.split-color-red-white` — Split Color Red White (order 280) · animated
- `concat.fade-in` — Fade In (order 281) · animated
- `concat.fade-in-up` — Fade In Up (order 282) · animated
- `concat.fade-in-down` — Fade In Down (order 283) · animated
- `concat.fade-in-left` — Fade In Left (order 284) · animated
- `concat.fade-in-right` — Fade In Right (order 285) · animated
- `concat.slide-down` — Slide Down (order 286) · animated
- `concat.slide-left` — Slide Left (order 287) · animated
- `concat.slide-right` — Slide Right (order 288) · animated
- `concat.scale-up` — Scale Up (order 289) · animated
- `concat.scale-down` — Scale Down (order 290) · animated
- `concat.pop-in` — Pop In (order 291) · animated
- `concat.bounce-in` — Bounce In (order 292) · animated
- `concat.flip-in` — Flip In (order 293) · animated
- `concat.wave-in` — Wave In (order 294) · animated
- `concat.stomp` — Stomp (order 295) · animated
- `concat.drop-in` — Drop In (order 296) · animated
- `concat.swing-in` — Swing In (order 297) · animated
- `concat.rise-in` — Rise In (order 298) · animated
- `concat.zoom-rotate` — Zoom Rotate (order 299) · animated
- `concat.compress` — Compress (order 300) · animated
- `concat.expand` — Expand (order 301) · animated
- `concat.elastic-pop` — Elastic Pop (pop-based) (order 302) · animated
- `concat.fade-out` — Fade Out (order 303) · animated
- `concat.dissolve` — Dissolve (order 304) · animated
- `concat.slide-out-down` — Slide Out Down (order 305) · animated
- `concat.slide-out-up` — Slide Out Up (order 306) · animated
- `concat.slide-out-left` — Slide Out Left (order 307) · animated
- `concat.slide-out-right` — Slide Out Right (order 308) · animated
- `concat.zoom-out-exit` — Zoom Out Exit (order 309) · animated
- `concat.pop-out` — Pop Out (order 310) · animated
- `concat.spin-out` — Spin Out (order 311) · animated
- `concat.flip-out` — Flip Out (order 312) · animated
- `concat.drop-out` — Drop Out (order 313) · animated
- `concat.swing-out` — Swing Out (order 314) · animated
- `concat.rise-out` — Rise Out (order 315) · animated
- `concat.pulse-loop` — Pulse Loop (order 316) · animated
- `concat.breathe-loop` — Breathe Loop (order 317) · animated
- `concat.shake-loop` — Shake Loop (order 318) · animated
- `concat.bounce-loop` — Bounce Loop (order 319) · animated
- `concat.swing-loop` — Swing Loop (order 320) · animated
- `concat.float-loop` — Float Loop (order 321) · animated
- `concat.rotate-loop` — Rotate Loop (order 322) · animated
- `concat.flash-loop` — Flash Loop (order 323) · animated
- `concat.neon-flicker-loop` — Neon Flicker Loop (order 324) · animated
- `concat.jitter-loop` — Jitter Loop (order 325) · animated
- `concat.wave-loop` — Wave Loop (order 326) · animated
- `concat.heartbeat-loop` — Heartbeat Loop (order 327) · animated
- `concat.tilt-loop` — Tilt (swing-based) (order 328) · animated
- `concat.zoom-pulse-loop` — Zoom Pulse Loop (order 329) · animated
- `concat.glitch-loop` — Glitch Loop (order 330) · animated
- `concat.stomp-loop` — Stomp Loop (order 331) · animated

### CapCut catalog C+D (100 presets, orders 332–431)
- `concat.gold-metallic` — Gold Metallic (order 332) · animated
- `concat.rose-gold-metallic` — Rose Gold Metallic (order 333) · animated
- `concat.bronze-copper` — Bronze Copper (order 334) · animated
- `concat.platinum-metallic` — Platinum Metallic (order 335) · animated
- `concat.chrome-rainbow` — Chrome Rainbow (order 336) · animated
- `concat.neon-red` — Neon Red (order 337) · animated
- `concat.neon-green` — Neon Green (order 338) · animated
- `concat.neon-yellow` — Neon Yellow (order 339) · animated
- `concat.neon-white` — Neon White (order 340) · animated
- `concat.neon-multi` — Neon Multi-Color (order 341) · animated
- `concat.outline-thin` — Outline Thin (order 342) · animated
- `concat.outline-thick` — Outline Thick (order 343) · animated
- `concat.outline-double-look` — Outline Double Look (order 344) · animated
- `concat.outline-dotted-look` — Outline Dotted Look (order 345) · animated
- `concat.outline-gradient` — Outline Gradient (order 346) · animated
- `concat.gradient-blue-purple` — Gradient Blue Purple (order 347) · animated
- `concat.gradient-orange-red` — Gradient Orange Red (order 348) · animated
- `concat.gradient-green-teal` — Gradient Green Teal (order 349) · animated
- `concat.gradient-pink-purple` — Gradient Pink Purple (order 350) · animated
- `concat.gradient-black-white` — Gradient Black White (order 351) · animated
- `concat.gradient-duotone` — Gradient Duotone (order 352) · animated
- `concat.3d-block-look` — 3D Block Look (order 353) · animated
- `concat.3d-isometric-look` — 3D Isometric Look (order 354) · animated
- `concat.3d-metallic-look` — 3D Metallic Look (order 355) · animated
- `concat.3d-cartoon-look` — 3D Cartoon Look (order 356) · animated
- `concat.3d-glass-look` — 3D Glass Look (order 357) · animated
- `concat.wood-brown-gradient` — Wood Brown Gradient (order 358) · animated
- `concat.marble-white-grey` — Marble White Grey (order 359) · animated
- `concat.fire-orange-gradient` — Fire Orange Gradient (order 360) · animated
- `concat.galaxy-purple-gradient` — Galaxy Purple Gradient (order 361) · animated
- `concat.ice-blue-gradient` — Ice Blue Gradient (order 362) · animated
- `concat.glitter-gold-gradient` — Glitter Gold Gradient (order 363) · animated
- `concat.shadow-drop` — Drop Shadow (order 364) · animated
- `concat.shadow-long-look` — Long Shadow Look (order 365) · animated
- `concat.shadow-soft-glow-look` — Soft Glow Look (order 366) · animated
- `concat.shadow-hard-look` — Hard Shadow Look (order 367) · animated
- `concat.shadow-multi-look` — Multi Shadow Look (order 368) · animated
- `concat.retro-80s` — Retro 80s (order 369) · animated
- `concat.retro-70s-disco` — Retro 70s Disco (order 370) · animated
- `concat.retro-60s-pop-art` — Retro 60s Pop Art (order 371) · animated
- `concat.retro-vintage-film` — Vintage Film (order 372) · animated
- `concat.retro-vhs-look` — VHS Analog Look (order 373) · animated
- `concat.retro-art-deco` — Art Deco (order 374) · animated
- `concat.cartoon-bubbly` — Cartoon Bubbly (order 375) · animated
- `concat.cartoon-graffiti` — Cartoon Graffiti (order 376) · animated
- `concat.cartoon-sticker-peel-look` — Sticker Peel Look (order 377) · animated
- `concat.cartoon-crayon-chalk-look` — Crayon Chalk Look (order 378) · animated
- `concat.cartoon-doodle-look` — Doodle Look (order 379) · animated
- `concat.dark-blood-horror` — Blood Horror (order 380) · animated
- `concat.dark-toxic-acid` — Toxic Acid (order 381) · animated
- `concat.dark-cracked-look` — Cracked Look (order 382) · animated
- `concat.dark-metal` — Dark Metal (order 383) · animated
- `concat.dark-electric-lightning` — Electric Lightning (order 384) · animated
- `concat.pink-pastel` — Pastel Pink (order 385) · animated
- `concat.pink-hot` — Hot Pink (order 386) · animated
- `concat.purple-velvet` — Purple Velvet (order 387) · animated
- `concat.purple-lavender` — Lavender (order 388) · animated
- `concat.red-crimson` — Crimson Red (order 389) · animated
- `concat.red-fire` — Fire Red (order 390) · animated
- `concat.red-metallic` — Red Metallic (order 391) · animated
- `concat.red-outline` — Red Outline (order 392) · animated
- `concat.red-3d-look` — Red 3D Look (order 393) · animated
- `concat.gold-classic` — Classic Gold (order 394) · animated
- `concat.gold-foil-look` — Gold Foil Look (order 395) · animated
- `concat.gold-outline` — Gold Outline (order 396) · animated
- `concat.gold-3d-look` — Gold 3D Look (order 397) · animated
- `concat.gold-black-luxury` — Black and Gold (order 398) · animated
- `concat.teal-solid` — Teal Solid (order 399) · animated
- `concat.teal-neon-outline` — Teal Neon Outline (order 400) · animated
- `concat.teal-gradient` — Teal Gradient (order 401) · animated
- `concat.cool-ice-blue` — Ice Blue (order 402) · animated
- `concat.multicolor-tie-dye-look` — Tie-Dye Look (order 403) · animated
- `concat.multicolor-holographic-look` — Holographic Look (order 404) · animated
- `concat.multicolor-burst` — Color Burst (order 405) · animated
- `concat.multicolor-gradient-mesh-look` — Gradient Mesh Look (order 406) · animated
- `concat.minimal-title-fade` — Minimal Title Fade (order 407) · animated
- `concat.minimal-title-slide` — Minimal Title Slide (order 408) · animated
- `concat.cinematic-title-rise` — Cinematic Title Rise (order 409) · animated
- `concat.cinematic-title-fade` — Cinematic Title Fade (order 410) · animated
- `concat.social-media-pop` — Social Media Pop (order 411) · animated
- `concat.social-media-slide` — Social Media Slide (order 412) · animated
- `concat.lower-third-slide` — Lower Third Slide (order 413) · animated
- `concat.lower-third-fade` — Lower Third Fade (order 414) · animated
- `concat.cta-pop` — Call to Action Pop (order 415) · animated
- `concat.cta-pulse` — Call to Action Pulse (order 416) · animated
- `concat.lyric-quote-fade` — Lyric Quote Fade (order 417) · animated
- `concat.counter-number-pop` — Counter Number Pop (order 418) · animated
- `concat.intro-zoom` — Intro Zoom (order 419) · animated
- `concat.outro-fade` — Outro Fade (order 420) · animated
- `concat.split-text-slide` — Split Text Slide (order 421) · animated
- `concat.glitch-text-flicker` — Glitch Text Flicker (order 422) · animated
- `concat.glitch-text-jitter` — Glitch Text Jitter (order 423) · animated
- `concat.bounce-pop-title` — Bounce Pop Title (order 424) · animated
- `concat.pop-title-zoom` — Pop Title Zoom (order 425) · animated
- `concat.slide-wipe-title` — Slide Wipe Title (order 426) · animated
- `concat.zoom-scale-title` — Zoom Scale Title (order 427) · animated
- `concat.rotate-spin-title` — Rotate Spin Title (order 428) · animated
- `concat.shake-wobble-title` — Shake Wobble Title (order 429) · animated
- `concat.wobble-sway-title` — Wobble Sway Title (order 430) · animated
- `concat.lyric-quote-slide` — Lyric Quote Slide (order 431) · animated

### animations library: exit-only / cycle-only / in-out / reveal (60 presets, orders 432–491)
- `concat.exit-fade` — Fade Out (order 432) · animated
- `concat.exit-slide-up` — Slide Out Up (order 433) · animated
- `concat.exit-slide-down` — Slide Out Down (order 434) · animated
- `concat.exit-slide-left` — Slide Out Left (order 435) · animated
- `concat.exit-slide-right` — Slide Out Right (order 436) · animated
- `concat.exit-zoom-in` — Grow Out (order 437) · animated
- `concat.exit-zoom-out` — Shrink Out (order 438) · animated
- `concat.exit-pop` — Pop Out (order 439) · animated
- `concat.exit-drop` — Drop Out (order 440) · animated
- `concat.exit-rise` — Rise Out (order 441) · animated
- `concat.exit-spin` — Spin Out (order 442) · animated
- `concat.exit-flip` — Flip Out (order 443) · animated
- `concat.exit-swing` — Swing Out (order 444) · animated
- `concat.exit-squash` — Squash Out (order 445) · animated
- `concat.pulse-cycle` — Pulse (order 446) · animated
- `concat.breathe-cycle` — Breathe (order 447) · animated
- `concat.jitter-cycle` — Shake (order 448) · animated
- `concat.sway-cycle` — Swing Loop (order 449) · animated
- `concat.spin-cycle` — Rotate (order 450) · animated
- `concat.flicker-cycle` — Flash (order 451) · animated
- `concat.heartbeat-cycle` — Heartbeat (order 452) · animated
- `concat.wiggle-cycle` — Wiggle (order 453) · animated
- `concat.slide-up-in-out` — Slide Up In Out (order 454) · animated
- `concat.slide-down-in-out` — Slide Down In Out (order 455) · animated
- `concat.slide-left-in-out` — Slide Left In Out (order 456) · animated
- `concat.slide-right-in-out` — Slide Right In Out (order 457) · animated
- `concat.pop-in-out` — Pop In Out (order 458) · animated
- `concat.drop-in-out` — Drop In Out (order 459) · animated
- `concat.spin-in-out` — Spin In Out (order 460) · animated
- `concat.flip-in-out` — Flip In Out (order 461) · animated
- `concat.swing-in-out` — Swing In Out (order 462) · animated
- `concat.squash-in-out` — Squash In Out (order 463) · animated
- `concat.rise-in-out` — Rise In Out (order 464) · animated
- `concat.scale-up-in-out` — Scale Up In Out (order 465) · animated
- `concat.scale-down-in-out` — Scale Down In Out (order 466) · animated
- `concat.float-in-up` — Float In Up (order 467) · animated
- `concat.float-in-down` — Float In Down (order 468) · animated
- `concat.motion-mix` — Motion Mix (order 469) · animated
- `concat.karaoke-reveal-rise` — Karaoke Rise (order 470) · animated · reveal
- `concat.karaoke-reveal-slide-up` — Karaoke Slide Up (order 471) · animated · reveal
- `concat.karaoke-reveal-slide-left` — Karaoke Slide Left (order 472) · animated · reveal
- `concat.karaoke-reveal-slide-right` — Karaoke Slide Right (order 473) · animated · reveal
- `concat.karaoke-reveal-slide-down` — Karaoke Slide Down (order 474) · animated · reveal
- `concat.karaoke-reveal-drop` — Karaoke Drop (order 475) · animated · reveal
- `concat.karaoke-reveal-spin` — Karaoke Spin (order 476) · animated · reveal
- `concat.karaoke-reveal-flip` — Karaoke Flip (order 477) · animated · reveal
- `concat.karaoke-reveal-swing` — Karaoke Swing (order 478) · animated · reveal
- `concat.karaoke-reveal-squash` — Karaoke Squash (order 479) · animated · reveal
- `concat.karaoke-reveal-zoom-out` — Karaoke Compress (order 480) · animated · reveal
- `concat.karaoke-grow-look` — Karaoke Grow Look (order 481) · animated · reveal
- `concat.karaoke-scale-pulse` — Karaoke Scale Pulse (order 482) · animated · reveal
- `concat.karaoke-breathe` — Karaoke Breathe (order 483) · animated · reveal
- `concat.karaoke-glitch` — Karaoke Glitch (order 484) · animated · reveal
- `concat.karaoke-flicker` — Karaoke Flicker (order 485) · animated · reveal
- `concat.karaoke-heartbeat` — Karaoke Heartbeat (order 486) · animated · reveal
- `concat.karaoke-float` — Karaoke Float (order 487) · animated · reveal
- `concat.karaoke-wave` — Karaoke Wave (order 488) · animated · reveal
- `concat.karaoke-stomp` — Karaoke Stomp (order 489) · animated · reveal
- `concat.highlight-float` — Highlight Float (order 490) · animated · reveal
- `concat.highlight-zoom-rotate` — Highlight Zoom Rotate (order 491) · animated · reveal

## Cupcat visual identity — "Aurora" (redesign, 29 Nov 2026)

User direction (29 Nov 2026): the app must feel **0% Concat** — fully new to
users, user-friendly, better-looking than CapCut, every element premium,
nothing like Concat. Visual-only: no component/callback/property/global/
struct/i18n name changed anywhere, no new user-facing strings, no locale
edits, no Rust changes, no renamed files. Nothing of CapCut's actual UI,
assets, logo or layout is copied — the identity below is original.

### Identity

**Aurora** — dark-first, deep ink-violet surfaces, one signature violet
accent, warm amber as the single secondary signal (beats only). The old look
was flat neutral greys + sky-blue accent (#5fb8ff dark / #1f66d1 light) +
blue playhead + tight 7px corners + CapCut-proportioned dock (26 Nov); before
that, Concat's lime accent. Aurora differs from both on every axis: violet
undertones in every surface, violet accent + violet playhead, softer large
radii, roomier spacing, bolder titles, heavier icon strokes.

### Accent — reordered, not renamed

Accent names and order are persisted by name in settings.json and read by
Rust (`prefs.rs`, `lib.rs`), and the Settings dialog's labels are translated
strings, so the six names stay exactly as they are. What changed is the
ORDER and the VALUES: **Violet is now first (index 0) and therefore the
default** for every fresh install (the prefs fallback is "first accent when
nothing is remembered", and the theme file itself documents that reordering is
supported). Sky/Lime/Rose/Amber/Mint keep their hues and follow after.
`theme.slint` `accent-names`: `["Violet", "Sky", "Lime", "Rose", "Amber",
"Mint"]`. Both palettes' `accents` arrays were reordered identically.
`dialogs/settings.slint` `accent-labels` was reordered to match — this also
fixes a pre-existing upstream bug where the labels list was
[lime, sky, …] while the names were [sky, lime, …], so the first two dots
showed each other's label.

New Violet values — dark: accent `#8b7cff`, hover `#a394ff`, soft
`#8b7cff33`, on `#160b3d`; light: accent `#6a2fe0`, hover `#5724c2`, soft
`#6a2fe02e`, on `#ffffff`. The other five accents keep their old values.

### Palette (dark-first)

Dark — violet-tinted ink, never neutral grey:
`page #0f0e15`, `panel #1e1c29`, `raised #2a2739`, `well #161422`,
`field #342f47`, `field-hover #3e3856`, `field-active #4b4366`;
launch ladder `page #0b0a11`, `panel #14121d`, `well #0f0d16`,
`raised #1c1929`, `field #241f33`, `field-active #2f2942`;
`line #ffffff14`, `line-strong #ffffff2e`;
`fg #f6f5fb`, `fg-muted #aaa6c0`, `fg-dim #716d88`, `fg-hot #ffffff`;
`grip #e6e3f2`;
timeline `lane #171522`, `lane-alt #1c1929`, `ruler #141222`,
`grid #ffffff1e`, **`playhead #a78bfa`** (was sky `#5fb8ff`);
`wave-video #b9a8f5b3` (violet wash, was blue); `sample-ground #3b3550`;
`danger-wash #2b1518`, `danger-edge #5c2a30`; `page-fg-muted #aaa6c0`.
Media-kind marks keep their hues (they name what the engine names); their
`-well` grounds moved to the new violet-tinted darks
(video `#171b36`, audio `#122e22`, image `#2a1f38`, text `#331c2c`,
filter `#221f4e`, effect `#3d1a14`, adjustment `#371a3e`,
transition `#263213`, shape `#3b2e15`, sound-layer `#102f2e`).
Everything else functional (meter ramp, green, warn, danger, beat-bar amber
`#ffc53d`, stage black) is unchanged.

Light — cool porcelain with a violet-grey ground:
`page #d9d6e3`, `panel #f8f7fc`, `raised #ffffff`, `well #e4e1ee`,
`field #f1f0f7`, `field-hover #eae8f3`, `field-active #dcd8ea`;
launch ladder `page #c6c3d4`, `panel #efedf5`, `well #d9d6e4`,
`raised #f8f7fc`, `field #e4e1ee`, `field-active #d0cddd`;
`fg #17161f`, `fg-muted #5a5768`, `fg-dim #8b8798`;
timeline `lane #eae8f2`, `lane-alt #e4e1ec`, `ruler #f8f7fc`,
`grid #0000001e`, **`playhead #6a2fe0`** (was `#1f66d1`);
`wave-video #5b3fb0b3`; video well `#e2e6fe`; `sample-ground #4a4459`;
`page-fg-muted #5a5768`.

### Type, shape, spacing (`theme.slint`)

Still Hanken Grotesk (the only bundled face — five static instances; a new
family would need new font files, out of scope for a visual-only pass).
Scale: `fs-xs 10`, `fs-sm 11`, `fs 12`, `fs-lg 13`, **`fs-xl 14→15`**,
`fs-input 15`, **`fs-display 34→40`**, `fs-prose 13`.
Weights: body 400, **`title 500→600`** (SemiBold, bundled), display 700.
Radii (softer, friendlier — the single biggest shape break from Concat):
`r-xs 3→4`, `r-sm 5→6`, **`r 7→10`**, `r-lg 12→16`, `r-xl 16→20`.
Metrics (roomier): **`h 28→30`**, **`gap 6→8`**, **`pad 14→16`**,
`label-w 62→68`.

### Icons (`icons.slint`)

Lucide stroked set kept (same glyphs, same names — redrawing 200+ glyphs is
out of scope) but the language is heavier and larger: `Stroked` weight
`1.9→2.05`, `Icon` default size `14→15px`. Toolbar/dock glyphs one step
larger where their owners set an explicit size.

### Layout proportions (Slint side only)

The dock tree itself lives in Rust (`dock.rs`, `default_dock`) and was NOT
touched. What moved in Slint: **title bar 32→36px** (`title-bar.slint`,
`app.slint` `sheets-top` + menu `request-y` follow), panel headers taller
with 600-weight titles, media-grid cards at `r-lg` with `gap` spacing, clip
corners at `Theme.r`, track headers wider, timeline playhead handle restyled
in the new violet, dialog sheets at `r-xl`, scrollbars re-toned to the new
line colours. See the per-track file lists in the redesign commit.

### What still looks like the old Concat/CapCut (honest list)

- The dock's seat arrangement (which pane sits where) is unchanged — it is
  Rust-owned and a visual-only pass cannot move it. The panes look new; the
  floor plan does not.
- Glyph shapes are the same Lucide set (heavier stroke, larger size only).
- Font family is still Hanken Grotesk (bundled; see above).
- Media-kind hues, meter ramp, green/warn/danger and the amber beat marks
  are unchanged on purpose — they are functional signals, not brand.
- The phone shell (`ui/phone/`) got only a colour re-tone via the shared
  tokens, not a layout redesign.
- No live screenshot exists of the new look on this VM (no display/GPU
  run); verification is the Slint compile + token review, not a visual
  check — the user should judge the built app against this section.

### Coordinator follow-ups (same pass)

- `IconButton` checked state (`primitives/panel.slint`): checked chip was
  `Theme.well` under an accent glyph — the old comment justified it for a
  lime accent ("a 20% tint behind eight of them turns a tray into a row of
  green slabs"). With the violet accent that reasoning no longer holds: the
  checked chip is now `Theme.accent-soft`, the same wash selected rows and
  tiles wear, so one active state reads the same everywhere. Comment updated.
- `PaneHeader` title (`workspace/pane.slint`): `fs-lg` → `fs-xl` (15px),
  still 600-weight in the 52px header.

## Cupcat layout — "Rail" (layout-level redesign, 29 Nov 2026)

User direction (29 Nov 2026): Aurora only re-skinned — the editor design
did not change. This pass is a REAL layout change, not a re-skin: where it
clashes with Aurora, this wins. It directly supersedes Aurora's honest-list
item "The dock's seat arrangement (which pane sits where) is unchanged — it
is Rust-owned and a visual-only pass cannot move it": the arrangement IS
moved now, in layout Rust, which this stream owned.

### What changed

**1. Default dock — timeline full width (`src/dock.rs`, `default_dock`).**
The tree was root-columns [top rows [media | preview, timeline] | inspector]
— the timeline stopped at the inspector's left edge and the inspector owned
the full height of the window. It is now root-rows [top columns [media |
preview | inspector], timeline]: the inspector is a column over the top row
only, and the timeline runs edge to edge underneath all three seats. Same
proportions (library 0.22, inspector 0.22, timeline 0.35 of height).
`the_default_dock_is_a_capcut_like_editor` updated to the new seat order
(Media, Preview, Inspector, Timeline) and pins the timeline at x 0, full
1600px width at the 1600×900 probe, one 8px gutter below the top row.
Re-docking, splitting, drag-to-split and closing are untouched — this is
only the opening arrangement.

**2. Library — top page strip → left vertical rail
(`ui/workspace/media-pane.slint`).** The ten page chips (Media, Audio, Text,
Captions, Stickers, Transitions, Effects, Filters, Adjustments, Templates)
were a 52px strip across the top that had to be scrolled sideways in a
narrow seat, with labels elided to nothing. They are now an 80px rail down
the pane's left edge: switcher on top, then the ten chips stacked (48px
each, icon over label at `fs-xs`, wheel-scrolled via `PaneScroll` when the
pane is short), hairline between rail and browsing area. Same ten pages, same
order, same tab numbers, same click and drag behaviour (`LibraryTab`
unchanged except a `label-size` property, default `fs-sm`); the strip's
`Flickable` + `StripEnd` chevrons + `strip-floor` are deleted. The rail
width is measured, not guessed: longest label "Adjustments" is 55.9px at
10px Medium (bundled Hanken Grotesk), so a 72px chip leaves it room.
The category sidebar and card grid are untouched, beside the rail.

**3. Pane headers — 52px → 40px, switcher leads (`ui/workspace/pane.slint`,
`preview-pane.slint`, `keyframes-pane.slint`, `speech-pane.slint`,
`config-pane.slint`, `seat.slint`).** `PaneHeader` now owns the view
switcher and renders it FIRST, then the title, then the pane's own actions
— every pane's header reads switcher → name → actions. The inspector's
three custom bars (Details / Transition / clip tabs) match: 40px, switcher
first, tabs after it. The 52px existed only because the library's tab strip
set the height for all headers; with the pages in a rail, the bars are the
height of what they carry, and the panes gain 12px back. `Seat`'s drag
grip follows: 40px for every pane but the timeline (33px tab strip).

**4. Title bar — Cupcat mark (`ui/title-bar.slint`).** A 20px tile of the
app icon (`cupcat_logo_256.png`, the same file the window icon is) before
the File menu, on both screens. It takes no presses; the drag region
underneath still drags. This retires Aurora's "No mark and no wordmark"
comment.

**Structural (not visual): `PaneScroll` moved out of `pane.slint` into new
`ui/workspace/pane-scroll.slint`, verbatim, imports re-pointed in 6 files
(`pane-switcher`, `media-pane`, `speech-pane`, `config-pane`,
`dialogs/export`, `dialogs/settings`).** Required, not cosmetic: `PaneHeader`
owning the switcher means `pane.slint` imports `pane-switcher.slint`, and
the switcher's menus need `PaneScroll` — Slint 1.18 refuses the resulting
recursive import (proven by a failed scratch compile before the move).
No behaviour change; the component is byte-identical.

### What was considered and NOT changed

- **Timeline tray + tabs into one row:** rejected — the tray is a long row
  of button groups and would overflow at the 900px minimum window width.
  The tray, tabs, lanes, track headers and VU meters are otherwise
  untouched; the timeline's layout change is its new full-width seat (1).
- **Preview transport as a floating pill over the stage:** rejected — it
  would cover the bottom 46px of the stage and steal its gestures. The
  transport stays a bar under the viewport.
- **Phone shell (`ui/phone/`):** untouched — no dock, no pane headers there.
- **Glyphs, font family, Aurora palette/radii/spacing:** untouched — this
  pass is arrangement, not identity.

### Verification (this stream)

- **Slint:** scratch `slint-build =1.18.1` project (repo's `build.rs`
  shape: `EmbedFiles`, 512MB-stack thread) compiling `ui/app.slint` —
  **PASS**, only the two pre-existing `viewport-height` deprecation
  warnings in `primitives/modal.slint` (untouched file).
- **Rust:** `cargo fmt -p concat -- --check` **clean**. The real
  `src/dock.rs` compiled in a scratch crate via `#[path]` with stub
  Slint-generated types: **all 6 `saved_tests` pass**, including the
  updated default-dock test (one assertion first failed on the forgotten
  8px gutter and was corrected to pin it).
- **Diff re-read** before reporting; no other stream's files touched, no
  forbidden files touched, nothing committed, no build triggered.

### Caveats for the coordinator / user

- **A saved layout beats the new default.** `Studio::new` restores the
  saved dock when Settings says to remember the layout (default ON), so
  any machine that already ran Cupcat keeps the OLD arrangement until the
  layout is reset; the new dock shows on fresh installs, or when the saved
  dock cannot be read. If the user is to SEE this change, that needs a
  decision (reset affordance / one-time migration) — not taken here.
- **No live screenshot** exists on this VM; the GitHub build is the final
  typecheck and the built exe is the only live-behaviour check. The media
  rail's chip labels were measured against the bundled font, not rendered.

## CaptionCraft studio port — 120 templates + 54 animations (29 Nov 2026)

Source: the user's own HTML showcase file,
`captioncraft_ultimate_studio_120_templates_54_animations.html`
("CaptionCraft Ultimate Studio — 120 Templates & 54 Animations"). Only the
template/animation DATA was ported (names, fonts, colours, keyframe
behaviour) as original Cupcat implementations. No image or font asset was
copied from the file; every preset uses a bundled face only.

### What landed

- **120 new presets** `concat.cc-<html-id>` (orders 492–611), one per HTML
  template, in its 10 categories (Viral Shorts 20, CapCut Viral 12,
  Storytelling 12, Podcast 12, Neon/Cyber 12, Luxury 12, Anime/Phonk 10,
  Retro/VHS 10, Lyric 10, Educational 10). Library total now **603**.
- **54 new animation entries** in `CAPTION_ANIMATIONS`
  (`src/panes/captions.rs`), in the HTML's 6 families (Viral Pop & Bounce
  12, Kinetic & Smooth 12, Karaoke & Highlight 8, 3D & Flip 7, Glitch & FX
  8, Cinematic & Reveal 7). Library total now **110**. Every entry differs
  from every other by name and by combo (generator-checked against the old
  56 and within the 54; 12 first-draft collisions re-comboed).
- **46 of the new presets carry `reveal = true`** (per-word active
  highlight), so the harness's reveal total is now **99** (was 53).
  Revealing presets carry a `-karaoke` / `-highlight` id suffix, which is
  what the harness's reveal rule keys on. The preset harness's pinned
  count was updated 53 → 99 in `~/workspace/preset-harness/src/main.rs`
  (local verification tool only, not shipped code; the repo's own tests do
  not pin the count).
- **Harness: 603/603 files parse, 0 failed, 0 unknown animation names,
  0 font-coverage failures. HARNESS PASS.**

### Font mapping (HTML Google Font → bundled face)

| HTML | Bundled | HTML | Bundled |
|---|---|---|---|
| Anton | Anton | Oswald | Staatliches (condensed) |
| Bangers | Bangers | Permanent Marker | Permanent Marker |
| Bebas Neue | Bebas Neue | Playfair Display | DM Serif Display |
| Cinzel | DM Serif Display | Plus Jakarta Sans | Hanken Grotesk |
| Creepster | Mystery Quest | Poppins | Montserrat (geometric) |
| Inter | Inter | Rubik | Hanken Grotesk |
| Montserrat | Montserrat | Space Mono | Google Sans Code |
| Syne | Space Grotesk | | |

### Porting rules (HTML field → preset)

- `fontKey` → mapped face above; `fontWeight` as-is; `size` px → fontSize
  `size/380` clamped 0.07–0.15; `primaryColor` → `color` (rgba alpha
  becomes `opacity`); `highlightColor` → first-word run; `strokeWidth` px
  → `/250` capped 0.02; `textCase` uppercase→upper, title→original with
  Title-Case content; `italic`, `letterSpacing` → `tracking` as-is.
- `containerBgHex` + opacity → `background` plate (`#rrggbbaa`) with
  `backgroundRadius` (px/300, cap 0.05) and plate padding (px/400, cap 0.06).
- `defaultAnim` → `[animation] enter` with the HTML duration, mapped onto
  the 14 engine moves; looping HTML anims also get a `cycle` (heartbeat,
  float, flicker, jitter, wiggle, pulse).
- `content` = renamed template name; `sample` = its first word (the card
  draws it); `offsetY = 0.3` like the other caption presets.

### Honest approximations (what the renderer cannot do)

- **No blur**: `blur-focus-in` (6 templates) enters with zoom-in instead.
  No preset or animation name claims blur.
- **No text-shadow/glow**: `bgStyle: glow` (13 templates) keeps the accent
  as a highlight run; the glow itself is not drawn.
- **No gradient fill**: 7 gradient templates split the content into
  2–4 runs across the gradient stops (e.g. Gradient Glass cyan→violet→pink).
- **Active-word box/pill/marker** (10 templates): the box is behind the
  active word only in the HTML; Cupcat has no per-word background, so the
  accent becomes the whole-text plate (like the existing hormozi-pill) and
  the first word takes the active text colour. On a container plate the
  run takes the highlight colour instead, or dark-on-dark text would vanish.
- **No skew/tilt/scanlines/halftone/glass**: `cc-skew-neg`, `cc-tilt-neg`,
  `cc-vhs-scan`, `cc-halftone`, `cc-glass` dropped (7 templates).
- **No badges**: the HTML's badges (`GEO // ARCHIVE`, `SIDE A • 33 RPM`,
  `▲ +24.8% MARKET`, `● PLAY 1994-11-29`, `💥 BOOM!`, `🎙 HOST`,
  `</> CODE`, `CASE #404`) are not carried — presets have no badge field.
- **No per-word stretch**: a pose's `sx`/`sy` (squash) has no Slint
  equivalent — `transform-scale` is uniform — so a squash reads as a zoom
  with its rise and fall, not a true squash. Same on cards and rows.
- **VHS tracking / RGB split / chromatic aberration**: approximated with
  the nearest move + jitter/flicker loop; no channel-split rendering exists.

### Trademarked / brand names — replaced, not copied

Hormozi → Viral, MrBeast → Beast Impact, CapCut prefix dropped, Netflix →
Classic Sub, Vox → Explainer Yellow, Johnny Harris → Map Label,
MagnatesMedia → Gold Serif, Joe Rogan → Podcast Bold, Diary of a CEO → CEO
Serif, Chris Williamson → Podcast Minimal, Lex Fridman → Mono Talk,
Huberman → Clean Lab, Impulsive → Yellow Bar, Valorant → Tactical Red,
Twitch → Purple Glow, Vogue → High Fashion, Gstaad → Old Money, JJK →
Cursed Purple, VHS 1994 → Retro 1994, MTV → 90s Yellow, Spotify → Lyric
Fade, Duolingo → Fun Pill, Notion → Clean Note, BBC → Doc Clean, National
Geo → Geo Frame. Animation names: Hormozi Pop → Viral Pop, CapCut Bounce In
→ Reel Bounce In, Blur Focus In → Soft Focus In, VHS Tracking Jump →
Tracking Jump. The file's own brand name "CaptionCraft" is used nowhere in
the app; no tier badges (LOCAL/PRO), favourites, or search from the studio
page were copied. First names that are generic (Sara, Luke, Leila, Maya,
Karl, Noah, Ella, Tracy, Tayo, Kendrick) were kept.

### Auto-playing previews (CapCut-style)

- `TextPresetData` gained `enter-place` / `cycle-place` (Rust
  `preset_card()` fills them with the existing `motion_place()` helper).
- Every `PresetCard` loops its preset's own entrance from `MotionTiles`
  (33ms `Timer`, frames already hold their rest at the end, so the card
  plays, holds, and goes round again) — always, not only on hover. A
  preset with no entrance falls back to its loop; a still preset stays
  still. The plate travels with the sample so a slide never leaves its
  plate behind.
- Every Animations-tab row loops its entry's entrance the same way, on a
  small "Aa" at the row's right end (small wander amplitudes so it stays
  in its corner).
- Limit: all cards/rows tick at 30fps whenever the panel exists, including
  off-screen ones — Slint has no visibility gating (no IntersectionObserver
  equivalent), and a layout's height always depends on its parent's height,
  so a wrapper sized to the grid is a binding loop. Transforms are
  GPU-composited (no text re-rasterisation per frame), so the cost is the
  timer ticks, not redraws. If the panel ever feels heavy, the honest fix
  is hover/selected-only playback like `MotionCard` does — not a fake
  static preview.

### Studio design restyle (Captions panel only)

- Templates tab: `PresetGrid`/`PresetCard` take a `studio` flag (default
  off — the Text page and phone editor are unchanged). Studio cards: dark
  card `#181c29`, border `#252c40`, hover `#202638` with indigo `#6366f1`
  border, 12px radius, white `#f1f5f9` name. Studio accent indigo
  `#6366f1` (the HTML's accent) is used for selected/hover states here,
  not the Aurora violet.
- Animations tab: library rows restyled to studio cards (`#181c29`,
  `#252c40` border, selected `#202638` + `#6366f1` border, 36px tall,
  name `#f1f5f9`, family `#94a3b8`, heading `#f1f5f9`) with the "Aa"
  auto-preview at the right.
- Deliberately NOT copied: the full-bleed studio section background
  (`#0b0d12`) — a wrapper Rectangle sized to its layout is a binding loop
  in Slint 1.18 (proven with a minimal repro), so the studio identity is
  carried by the cards/rows, not a section ground. The tab switcher and
  the Style tab stay Aurora, and the In/Out/Loop pickers under the library
  stay Aurora (shared controls, also used by the clip Animate panel).
- Generator: `/tmp/cc-gen/gen.py` (deterministic; re-running it against the
  landed state aborts on purpose — it sees its own output as collisions).

### Verification (29 Nov 2026)

- Preset harness: **PASS** (603/603, 0 failed, 0 unknown animation names,
  99 reveal, 0 font-coverage failures). Generator checks: 0 exact visible
  duplicates vs the old 483, 0 invisible-on-plate, ids unique, orders
  492–611.
- `cargo fmt -p concat -- --check`: exit 0.
- Scratch slint-build (1.18.1, repo's `CompilerConfiguration` +
  `EmbedFiles`, big-stack thread) compiling the real `ui/app.slint`:
  **PASS** — only the 2 pre-existing `viewport-height` deprecation warnings
  in `modal.slint` (also at HEAD). Generated `app.rs` confirms
  `TextPresetData.enter-place/cycle-place: i32` and the card bindings
  indexing `MotionTiles.enter/cycle` by them. The scratch project proved
  two Slint facts the hard way: `scale`/`rotation` do not exist in 1.18
  (use `transform-scale`/`transform-rotation`), and a `Rectangle` sized to
  a child layout is always a binding loop.
- NOT verified on this VM: the full Rust typecheck / `cargo test -p concat`
  (same pre-existing blockers — `ort-sys` download 403, OOM on the full
  crate) and no live behaviour test — whether the cards visibly loop in the
  built app can only be seen in run #6. The GitHub build is the final
  typecheck.

## Caption system redo — CapCut behaviour, real primitives + Rail migration (29 Nov 2026)

Build #6 was rejected by the user: animations not right, editor design
unchanged. This pass redid the caption system for real instead of
re-combining old moves. Detail lives in three files at the repo root:
`CAPCUT-CAPTION-SPEC.md` (CapCut behaviour spec, research stream),
`CAPTION-PIPELINE-AUDIT.md` (what the old pipeline actually did),
`CAPTION-PRIMITIVES-NOTES.md` (what changed, primitives, limits).

### What changed
- Word timings are persisted now (`Title.word_timings`); a restyle no
  longer silently downgrades whisper-synced reveal to an even split.
- Active-word highlight in the render path (caption-reveal shader):
  Travel (spoken word brightens, the rest dim) and Fill (revealed words
  stay lit — real karaoke fill). The Animations-tab rows now carry a
  TRAVEL/FILL badge so the mode is visible before picking.
- Per-word arrival effects in the same shader: Soft (fade), Pop
  (fade + flash), Slide (pixel resample rise). Typewriter is word-level.
- New whole-clip primitives: `Move::Bounce`, `Move::Elastic`,
  `Move::Stomp`, `Cycle::Drift`, `Cycle::Shimmer` (17 moves, 11 cycles).
- Proportional timing: enter/exit/loop scale with caption length and
  word count; a sub-second caption still completes a loop lap.
- Library 110 → 116 entries; honest renames everywhere a name promised
  an undeliverable visual (Glow → Bright, 3D & Flip → Flip & Turn,
  Premium → Showcase, "Typewriter Cursor" → "Word Typewriter", ~25 more
  — full list in CAPTION-PRIMITIVES-NOTES.md §6).
- Editor layout "Rail" (see section above) + a one-time layout
  migration (`LAYOUT_VERSION = 1`): existing installs get the new Rail
  default on first launch; custom arrangements after that are kept.

### Still impossible (honest)
Real blur, text glow, per-word accent colour, per-word independent
transforms/scale, per-character animation, gradient text, true 3D,
animated tracking/stroke/plate. Brighten is mostly visible on
non-white text; on white captions the emphasis comes from dimming
the other words. Slide is a pixel resample, not a glyph move.

### Verification (coordinator, this pass)
- Preset harness: **PASS** (0 font-coverage failures).
- `cargo fmt --all -- --check`: exit 0.
- `cargo test -p concat-doc`: all 13 suites pass. `cargo test -p
  concat-core --lib`: 98 passed. `cargo test -p concat-effects
  --lib`: 80 passed (WGSL compiles via naga).
- Scratch slint-build (1.18.1, repo's `CompilerConfiguration` +
  `EmbedFiles`, big-stack thread) compiling the real `ui/app.slint` on
  the final merged tree: **PASS** — only the 2 pre-existing
  `viewport-height` deprecation warnings in `modal.slint` (untouched
  file). Generated `app.rs` confirms `CaptionAnimationEntry.highlight:
  i32` and the row badge/padding bindings, plus the earlier
  `captions_anim_jump_token` / `captions_panel_tab` fix intact.
- NOT verified on this VM: the full `concat` GUI crate typecheck
  (`ort-sys` download 403, OOM), `concat-host`/`concat-api` checks
  (pre-existing `concat-media` ffmpeg errors, untouched code), and no
  live behaviour test — the GitHub build is the final typecheck, and
  whether the highlight reads on screen can only be seen in the
  built exe.
