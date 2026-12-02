# CapCut → Cupcat full coverage table (Build #11, Stream 16)

**Scope:** `CAPCUT-FIRSTHAND-ANALYSIS.md` Parts 1–7 as they stand (30 Nov 2026).
**Status: AUDIT ONLY — no code changed, nothing committed or pushed.**
**Build #13 update (Stream F, 2 Dec 2026):** §§8–10 updated for the 103 new
packages (5 transitions, 62 filters, 36 effects) — rows moved MISSING-PORTABLE →
HAVE, HD Pet moved to IMPOSSIBLE; totals in §21. The rest of the table is
unchanged audit.
Repo: `~/workspace/concat`, branch `cupcat-rename-anim`, HEAD `f1f183f3` (Build #10)
plus uncommitted Build #11 work (see §0).

> **PASS-7 RESOLVED — read first.** The loose-ends browser pass (Part 7) landed
> 30 Nov 2026 ~21:15 PKT (pass 6, 20:48–21:15 PKT): Overlay panel, AI-avatar add
> method, whether stickers animate, applying a Curve preset / Mask shape /
> Background option / Smart tool, Brand kit, text-to-speech. Every Part 7 item
> now has a verdict in §26; the affected rows carry a "(Part 7 update,
> 30 Nov 2026)" note. Two §25 items the pass did not cover (Presets
> batch-apply scope, Combo + In combine) stay UNCONFIRMED.

## 0. How this table was built

- **Sources:** `CAPCUT-FIRSTHAND-ANALYSIS.md` Parts 1–6 (whole file, ~650 lines);
  Build #11 stream reports in-tree: `CAPTIONS-TAB-COVERAGE.md` (Stream B3, Build #10,
  carried forward), `CAPCUT-EFFECTS-MAP.md` (Stream 9), `CAPCUT-FOOTAGE-COMBO-MAP.md`
  (Combo map), `EFFECTS-TRANSITIONS-PREP-MAP.md` (prep map).
- **HAVE was verified against code, not guessed.** Every HAVE cites a file + line or
  function. Counts re-checked 30 Nov 2026: caption library **240** entries
  (`src/crates/concat/src/panes/captions.rs:1082`, `CAPTION_ANIMATIONS`);
  `Move::ALL` **18**, `Cycle::ALL` **11** (`src/crates/concat-core/src/motion.rs:64,257`);
  effects packages **323** = 99 effect + 131 filter + 68 transition + 25 audio
(`src/crates/concat-effects/packages/`, by `effect.toml` kind; Build #13 Stream F,
2 Dec 2026: +5 transitions, +62 filters, +36 effects over Build #12's 220); bundled fonts **52**
  (`src/crates/concat-text/fonts/`); text presets **646** dirs
  (`src/crates/concat/text-presets/`, incl. 43 `concat.cc-tpl-*`); whisper languages
  **100** (`src/crates/concat-speech/src/transcribe.rs:52`, `LANGUAGES`).
- **In-flight Build #11 work** (uncommitted, `git status`, 195 files changed) is
  credited as **IN BUILD #11** only where a file exists in the working tree. Stream
  numbers are named only where a comment in the tree names them (Stream 8 is named in
  `captions.slint` / `text-motion-picker.slint`); other in-flight work is identified
  by file, because the tree records no stream number for it — do not assume a number.
- **Effects (§8) and Combo (§7.3) per-name rows are NOT duplicated here**: their
  verdicts already exist per-name in `CAPCUT-EFFECTS-MAP.md` §A–B and
  `CAPCUT-FOOTAGE-COMBO-MAP.md`. This table rolls them up, lists every HAVE name,
  and counts them. Everything else is per-name in this file.
- **Name-only matching is flagged.** Where Part 5/6 knew an entry by name only
  (no behaviour observed), the row says so; a HAVE on a name-only match means the
  operation plainly matches, not that playback was compared.

## Verdicts

| Verdict | Meaning |
|---|---|
| HAVE | In Cupcat at HEAD (or in-flight, see note) — code reference given. |
| IN BUILD #11 | An in-flight stream built / is building it — file named. |
| MISSING-PORTABLE | Not in Cupcat, buildable with existing channels — one-line cost. |
| IMPOSSIBLE | Blocked by a missing channel (licensed content, cloud ML, per-word colour, real blur in the reveal renderer, person/face segmentation, particles, 3D, per-pixel warp, audio-reactive, etc.) — reason given. |
| UNCONFIRMED | Part 6 (or a pass) explicitly did not establish it — no verdict guessed. |
| UNSTUDIED | A pass could not open or observe it at all — contents unknown, no verdict guessed. |
| DISPUTED | Two stream reports contradict — both claims recorded, needs a code check. |

Standing rules: audit, not a port. No code, no renames, no copied assets, no commit, no push.
CapCut names below are factual reporting of observed labels, not copied assets.

---

## 1. Left sidebar — 11 items

| # | CapCut item | Verdict | Evidence / note |
|---|---|---|---|
| 1 | Media | HAVE | Library rail tab 0, Media — `media-pane.slint:2495` (`common.media`); bin import of the user's own files (`panes/media_bin.rs`). |
| 2 | Templates | IN BUILD #11 | Templates page built in-flight: `src/crates/concat/src/panes/templates.rs` + `src/crates/concat-core/src/templates.rs` (untracked) — 3 original built-ins, placeholder slots, one-click apply. CapCut's ~30 template categories are NOT ported (see §12). |
| 3 | Elements | IN BUILD #11 (partial) | Rail tab = Stickers page under CapCut's name (`media-pane.slint` rail comment: "Elements is the Stickers page (tab 2)… stock video and photos are not on it yet"). Stock video/photos: MISSING-PORTABLE (see §18). |
| 4 | Audio | HAVE (panel) / MISSING-PORTABLE (library) | Rail tab 3 (`common.audio`); Audio page = the user's own sounds only (`panes/sounds.rs` — "the user's own sounds, kept across projects"). Licensed music/SFX catalogue: MISSING-PORTABLE as a panel, IMPOSSIBLE as licensed content (see §11). |
| 5 | Text | HAVE | Rail tab 4 (`common.text`); text clips are `Content::Title` (`concat-doc/src/model/item.rs:200`); Text page with Templates/Style/Animations (`media-pane.slint:1926`). |
| 6 | Captions | HAVE | Rail tab 5 (`captions.captions`); CaptionsPanel tabs Templates/Style/Animations (`media-pane.slint:1926`); 240-entry library (`panes/captions.rs:1082`). |
| 7 | Transcript | MISSING-PORTABLE | No transcript panel in the library pane (`media-pane.slint` rail comment: "Transcript has no page yet"). Transcription itself exists (whisper, `concat_speech::transcribe`); the transcript-as-editable-text panel does not. |
| 8 | Effects | HAVE | Rail tab 6 (`common.effects`); 99 effect + 131 filter packages (Build #13 Stream F); shelf `catalogue_effects / catalogue_filters` (`studio.rs:765-773`). |
| 9 | Transitions | HAVE | Rail tab 7 (`mediaPane.transitions`); 68 transition packages (Build #13 Stream F); shelf `catalogue_transitions` (`studio.rs:773,883`). |
| 10 | Filters | HAVE | Rail tab 8 (`mediaPane.filters`); 131 filter packages (Build #13 Stream F). Per-name mapping: §9. |
| 11 | Brand kit | MISSING-PORTABLE | Deliberately excluded in code (`media-pane.slint` rail comment: "Brand kit is a trial upsell and stays out"). Portable as saved brand presets (colours/fonts/logo) — one preset store + picker. (Part 7 update, 30 Nov 2026) Panel inventoried: a single card — "Keep your brand consistent across every video. Explore Brand Kit free during free trial." + one teal "Create" button; no brand assets, colours, fonts or logos listed; creating a kit is gated behind the free trial ("Create" not clicked). Verdict unchanged (MISSING-PORTABLE) but OUT OF SCOPE for Build #12 — see §26 row 8 / §27 exclusions. |

§1 subtotal: HAVE 7, IN BUILD #11 2, MISSING-PORTABLE 2, IMPOSSIBLE 0, UNCONFIRMED 0.

## 2. Right rails (per clip type)

### 2a. Video clip rail — Basic, Background, Smart tools, Audio, Animation, Speed

| CapCut rail item | Verdict | Evidence / note |
|---|---|---|
| Basic | HAVE | Inspector tabs for video: `["Basic", "Enhance", "Adjust", "Animate"]` (`config-pane.slint:392`); Basic panel = Transform + Mask + Blend + Stabilise + Color adjustment (Part 6 §(d) items mapped in §14, §15, §17, §17b). |
| Background | HAVE | Rail tab exists (`config-pane.slint:343-352`); canvas fill kinds black/blur/colour/still (`studio/backdrop.rs:22`). Pattern library: MISSING-PORTABLE (see §16). |
| Smart tools | HAVE (tab) — mixed inside | Tab exists (`config-pane.slint:336`: "Enhance is the AI-enhance entry, so it sits under Smart tools"). Contents mapped in §17: Remove background HAVE (DISPUTED detail), Enhance HAVE, Stabilise HAVE; Retouch / Relight / AI movement / Optical flow missing. |
| Audio | HAVE | Rail tab exists; clip audio chain, `clip.sound.keep_pitch` (`studio/inspector.rs:375`); audio packages 25 (`concat.echo`, `concat.lofi` etc. are audio-only, no WGSL). |
| Animation | HAVE | AnimatePanel (`clip-inspector.slint:3287`); In/Out/Loop pickers + Combo (in-flight, §7). Duration steppers exist (prep map §3). |
| Speed | HAVE | Speed tab: Normal + Curve, 8 tiles, presets montage/hero/bullet/jump-cut/flash-in/flash-out (`speed_ramp.rs:58-88`, in HEAD). Smooth slow-mo switch: IMPOSSIBLE (see §13). |

### 2b. Text / caption clip rail — Presets, Basic, Text to speech, AI avatars, Animation

| CapCut rail item | Verdict | Evidence / note |
|---|---|---|
| Presets | HAVE | CaptionsPanel Templates tab (preset grid) + Style tab (`media-pane.slint:1926`); 646 text presets; Styles = preset look (face/weight/fill/stroke/plate, `style-picker.slint`). |
| Basic | HAVE | Style tab + Basic controls: font search + size + Fill/Stroke/Background/Shadow/Glow equivalents via preset fields (fill, plate, stroke, stroke-width — `style-picker.slint` `TextPresetData`); Opacity/Scale/Position/Rotate via Transform. Per-word highlight colour: IMPOSSIBLE (no per-word colour channel — same limit as CapCut's Basic). |
| Text to speech | MISSING-PORTABLE | No such inspector panel (`config-pane.slint:293-294`: "What the rail does NOT yet have: a Presets tab for titles, a Text to speech tab, an AI avatars tab"). TTS engine itself exists (Kokoro/Pocket voices, `concat_speech::tts::SpeakRequest`, `panes/speech.rs:673`) — only the rail tab wiring is missing. (Part 7 update, 30 Nov 2026) CapCut's panel inventoried: popup with Category combobox (Trending); voices on Basic + Custom Free tabs — Adam, Bill Jones, Cowboy Bob, Josh, Myra, Valentino, Natasha, Scarlett, Michael; "Commercial use" switch; "Sync speech and text" checkbox; voice customisation from a 5–30 s recording; "Apply to all". No speech was generated. CapCut's 9 voices are licensed — NOT portable as-is; the gap is the rail tab + a voice catalogue of Cupcat's own voices. Verdict unchanged (MISSING-PORTABLE) — see §26 row 9, §27. |
| AI avatars | IMPOSSIBLE | No such panel (same comment); no avatar model in the tree. Cloud generative-video presenter: no local equivalent — IMPOSSIBLE. (Part 7 update, 30 Nov 2026) Add method CONFIRMED — was UNCONFIRMED → now established: clicking a tile adds it at once as an overlay clip at the playhead; dragging does nothing. The placed clip's panel has Script (textbox, voice/language combobox, "Split to captions", "Apply to all", Pro-badged Apply) + Settings tabs (Appearance, Frame Full/Half/Close-up/Circle, Remove-background switch, Pro-badged Apply); the avatar is a placeholder until a script is applied/generated. Text-clip AI avatars picker: 20 characters + poses (Standing/Sitting/Walking/Holding phone) + Christmas variants, "Add" Pro-badged. Generation stays IMPOSSIBLE; the panel structure + click-to-add as overlay clip is the portable half (MISSING-PORTABLE) — see §26 row 2, §27. |
| Animation | HAVE | AnimatePanel; text clips browse the caption-library rows (Stream 8, `text-motion-picker.slint` header: "a text clip browses the caption library, not the moves"). |

### 2c. Sticker / overlay clip rail — Basic, Animation

| CapCut rail item | Verdict | Evidence / note |
|---|---|---|
| Basic (sticker) | IN BUILD #11 | Sticker clips exist in-flight (`ui/workspace/stickers.slint`, 15 original PNGs in `ui/assets/stickers/`); Basic = Transform only in CapCut (Scale/Position/Rotate, no Mask/Colour/Blend/Stabilise) — Cupcat shape Basic matches that shape (`config-pane.slint:299`: "A shape gets Basic and Animation, like a sticker or overlay"). |
| Animation (sticker) | IN BUILD #11 | Same AnimatePanel path as shapes (in-flight stickers page). (Part 7 update, 30 Nov 2026) Whether CapCut stickers animate: was UNCONFIRMED → now STATIC on the evidence (sparkler + SUBSCRIBE stickers visible in no captured frame, paused or during playback) — WITH the caveat in full: the preview did not composite overlay clips into the frames captured in this session (the "Add heading" text, known to be on the timeline, was also absent from the same stills), so "static" is NOT a confirmed property of the sticker file itself. Cupcat stickers are static PNGs, matching the observed presentation — see §18 row 13, §26 row 3. |

### 2d. Image / photo clip rail — Basic, Background, Smart tools, Animation (no Audio, no Speed)

| CapCut rail item | Verdict | Evidence / note |
|---|---|---|
| Basic | HAVE | Same Basic panel as video (Transform/Mask/Blend/Stabilise/Adjust). |
| Background | HAVE | Same Background tab (`config-pane.slint:343`). |
| Smart tools | HAVE (tab) | Same Smart tools tab (Enhance/Remove background/Stabilise apply to stills too; cutout modes cover photos — `studio/vision.rs`). |
| Animation | HAVE | Same AnimatePanel (In/Out/Combo for stills — Part 5 inference that a still uses the same popup; Cupcat `picture.motion` is shared by video/image/title/shape, `item.rs:44,327`). |
| (no Audio, no Speed) | HAVE | Matches: image rail omits Audio/Speed in Cupcat too (`config-pane.slint:343` — stills get no Audio/Speed tabs). |

### 2e. Overlay (contextual rail item)

| CapCut item | Verdict | Evidence / note |
|---|---|---|
| Overlay | UNSTUDIED | Part 6: "an 'Overlay' item also appears in the video clip's right rail contextually; NOT deep-dived." No `Overlay` concept exists in `concat-doc` model — Cupcat overlays are clips on upper lanes. (Part 7 update, 30 Nov 2026) Was UNCONFIRMED → now UNSTUDIED: the panel could not be opened in the pass — the rail item rendered off-screen in the narrow 839 px window ("not_visible" on every click) and the toolbar icon opened no panel. Contents unknown — nothing invented. See §26 row 1. |

§2 subtotal: HAVE 14, IN BUILD #11 2, MISSING-PORTABLE 1, IMPOSSIBLE 1, UNSTUDIED 1 (was UNCONFIRMED 1 — Overlay moved to UNSTUDIED, Part 7).
(Video 6 HAVE; text/caption 3 HAVE + 1 MISSING-PORTABLE + 1 IMPOSSIBLE; sticker 2 IN BUILD #11; image 5 HAVE; overlay 1 UNSTUDIED. The Speed row's Smooth-slow-mo gap and the Smart-tools mixed contents are sub-items, counted in §13/§17.)

## 3. Captions system

| # | CapCut item | Verdict | Evidence / note |
|---|---|---|---|
| 1 | Auto captions (Generate) | HAVE | Whisper.cpp in-process (`concat_speech::transcribe`); `CaptionsMsg::Begin/Cancel/Progress/Finished` (`panes/captions.rs:50-86`); segments carry per-word times (`transcribe.rs:850-862`, `Segment.words`). Free/local — no Pro gate, no sign-in. |
| 2 | 23 auto-caption languages | HAVE | Whisper `LANGUAGES`: **100** entries (`transcribe.rs:52`) + Auto-detect row (`captions.rs:66-67`) — superset of CapCut's 23. |
| 3 | No bilingual option | HAVE | Same: no bilingual track in Cupcat either (parity by absence). |
| 4 | Manual captions (Add text + Add) | HAVE | Caption list editing via title clips; `Command::AddTextClip` (`studio/placing.rs:493`); add flow in CaptionsPanel. |
| 5 | Upload caption file (.srt) | HAVE | `CaptionsMsg::ImportSrt / ImportSrtFrom` (`captions.rs:79-81`); `srt::parse` (`srt.rs:36`). |
| 6 | Upload caption file (.ass) | MISSING-PORTABLE | Import filter is `.srt` only (`captions.rs:347-349`). One more parser (`srt.rs` pattern). |
| 7 | Upload caption file (.lrc) | MISSING-PORTABLE | Same — one more parser. |
| 8 | Caption styles — Styles tab (unnamed tiles) | HAVE | Style picker: each row drawn in its own look (`style-picker.slint`); 646 presets, named (Cupcat names them; CapCut's are unnamed — a difference, not a gap). |
| 9 | Caption styles — Templates tab (pangram previews) | HAVE | Templates tab = preset grid with studio cards (`media-pane.slint:1982`); sample text drawn per preset. Pangram "THE QUICK BROWN FOX" not used — Cupcat draws "Aa"/own sample. |
| 10 | Basic — font search + combobox, 260+ fonts | HAVE (partial count) | Font picker over **52** bundled faces (`concat-text/fonts/`) + system fonts via fontdb; CapCut 260+ vs Cupcat 52 bundled — count gap, mechanism HAVE. |
| 11 | Basic — "Commercial use" switch | MISSING-PORTABLE | No commercial-use flag on fonts/presets. One metadata flag + filter chip. |
| 12 | Basic — size combobox (default 10) | HAVE | `SizeChanged` (`captions.rs:70`); size control in Style tab. |
| 13 | Basic — Fill / Stroke / Background / Shadow / Glow | HAVE | Preset fields fill / stroke / plate / shadow / glow equivalents (`style-picker.slint` `TextPresetData`: fill, plate, plated, stroke, stroke-width); glow/shadow via preset look. |
| 14 | Basic — Opacity 100% | HAVE | Opacity is a `Pose` channel (`motion.rs` `Pose.opacity`) and preset/look field. |
| 15 | Basic — Transform Scale / Position X/Y / Rotate | HAVE | Transform rows with keyframe diamonds (`studio/keyframes.rs`); Scale/Position/Rotate in Basic panel. |
| 16 | Basic — "Apply to all" (checked by default) | HAVE | Built in Build #11 part 1 (Stream 18): footer checkbox on the `CaptionAnimation` global + batch apply to all caption lanes. |
| 17 | Animation — "Apply to all" (unchecked) | HAVE | Built in Build #11 part 1 (Stream 18): same checkbox + batch apply as #16. |
| 18 | Presets — batch apply scope | UNCONFIRMED | Part 1: "Whether a Presets style applies to every caption or only the selected one was not conclusively established" (CapCut side). Cupcat side: presets apply per clip/look. |
| 19 | Caption editing — per-caption play + delete | HAVE | Timeline clip controls; Delete key; `Command::SplitClips` (`concat-doc/src/commands/mod.rs:677`) for splits. |
| 20 | Caption editing — Merge (concatenate, no space) | MISSING-PORTABLE | No caption-aware merge in the tree (no Merge in `panes/captions.rs` / `media-pane.slint`). Generic clip split exists; merge is a new caption-list command. |
| 21 | Caption editing — Split (Ctrl+B, timing only, text duplicated) | MISSING-PORTABLE | Generic `SplitClips` exists but is not caption-aware (no text-duplication rule for caption halves). One caption-list rule. |
| 22 | Caption editing — re-time by numbers | HAVE | Clip timing editable via inspector/timeline numeric fields; retime path `retime_caption_motion` (`studio/inspector.rs:520`). |
| 23 | Caption editing — re-time by drag edge | HAVE | Timeline edge-drag retiming is core timeline behaviour (lanes/model). |
| 24 | Caption track (own CC track above video) | HAVE | Caption lane look (`CaptionLook.motion`, `set_caption_motion`, `inspector.rs:482-521`); captions live on their own lane above video. |
| 25 | Caption export (footer download icon) | HAVE | `CaptionsMsg::ExportSrt / ExportSrtTo` (`captions.rs:83-85`); `srt::write` (`srt.rs:116`). Format is SRT. |
| 26 | Translation ("powered by Volctrans") | MISSING-PORTABLE | No caption translation anywhere in the tree (only UI i18n, `i18n.rs`). Needs a translation provider call — portable as an online call, not local. |
| 27 | Transcript panel (transcribe from speech) | MISSING-PORTABLE | Transcription engine HAVE (row 1); the Transcript panel itself does not exist (§1 row 7). |
| 28 | Shortcuts (Split sentence Enter, Text wrap Ctrl+Enter, zoom, undo/redo) | HAVE | Split/undo/redo/zoom are core editor commands (`SplitClips`, undo stack, timeline zoom). Caption-specific "Split sentence / Text wrap" keys: MISSING-PORTABLE (two caption-list shortcuts). Counted here as HAVE for the shared set; the two caption-specific keys are the gap — see §22 list. |
| 29 | Pro badges / paywall (Auto captions Pro, Karaoke Pop shield) | HAVE | No paywall in Cupcat: all caption features free/local (whisper + library). Parity by absence. |
| 30 | No watermark (guest preview) | HAVE | No watermark in Cupcat output. |

§3 subtotal: HAVE 22, MISSING-PORTABLE 7, UNCONFIRMED 1, IMPOSSIBLE 0, IN BUILD #11 0.
(Rows counted: 30. Row 28 counted HAVE; its two caption-specific keys are listed in §22 as a small MISSING-PORTABLE sub-item, not double-counted.)

---

## 4. Caption animations — In / Out / Loop / Captions

Shared model (Part 3/4): the four tabs are four browsers to pick **one** effect from.
In + Loop + Captions do NOT visibly combine (Part 4 re-test) — Cupcat's one-animation-
per-caption model matches observed behaviour. Duration: In/Out duration + Loop
duration, default 0.5 s, set-after-tile sticks (`dialogs/captions.slint:77-87`,
`CaptionAnimation` global; footer mirrors in `media-pane.slint:1936-1950`). The
Captions-tab spec's flip register (`CAPTIONS-TAB-SPEC.md` §44) is where Part 4
settled scope verdicts (e.g. Line-by-line Discoloration = line-scope).

Counts here use the Part 5 lists as printed, not the pass estimates: In lists 97
entries incl. None (~110 was the estimate), Out 68 incl. None (~70), Loop 107
incl. None (~89), Captions 67 incl. None (Part 4 tested all 67 tiles; Part 3's
~69 was an overcount). None tiles are not counted as effects.

"Library" = an entry in `CAPTION_ANIMATIONS` (`panes/captions.rs:1082`, 240 entries).
"Move/Cycle" = `Move::ALL` / `Cycle::ALL` (`motion.rs:64,257`). "Preset" =
`concat.cc-tpl-*` (`text-presets/`, orders 700–745). † = stand-in preset: the entry
exists and renders, but the effect's defining half (a colour, a per-word scale, a
frame) is impossible — the note says which half. † rows count as HAVE.

### 4a. Captions tab — 66 effects (from `CAPTIONS-TAB-COVERAGE.md`, Stream B3)

| # | CapCut effect | Verdict | Evidence / note |
|---|---|---|---|
| 1 | Zoom Out | HAVE | Preset `concat.cc-tpl-zoom-out` (733). Per-word shrink impossible — whole-line ZoomOut stand-in. |
| 2 | Spring | HAVE† | Preset `concat.cc-tpl-spring` (734) + library "Spring". Per-word spring impossible — Pop arrival stand-in. |
| 3 | Bounce Out | HAVE | Preset `concat.cc-tpl-bounce-out` (735) + library "Bounce Out". Per-word exit impossible — whole-line Bounce exit stand-in. |
| 4 | Rotational Color Cast | IMPOSSIBLE | Per-word rotation + hue sweep; no per-word transform, no per-word colour. (Part 4: observed behaviour was effectively plain white text.) |
| 5 | Iridescence | HAVE† | Preset `concat.cc-tpl-iridescence` (718). Rainbow sheen impossible — single-word cycling only. |
| 6 | Ripple | HAVE† | Preset `concat.cc-tpl-ripple` (722) + library "Ripple" (wave 0.5). Preset TOML has no `wave` key. |
| 7 | Shine II | HAVE | Preset `concat.cc-tpl-shine-2` (742; Shimmer stand-in, glow/skin dropped). |
| 8 | Ripple II | MISSING-PORTABLE | `wave` knob landed; no library entry or preset yet. One entry + one preset file. |
| 9 | Border pop-up Ⅱ | IMPOSSIBLE | Per-word border/frame; no per-word outline channel. (Active word: TEAL/CYAN background.) |
| 10 | Multiline Combo | MISSING-PORTABLE | Needs `line_step` knob (not built). One knob + one entry. |
| 11 | Border Pops Up | IMPOSSIBLE | Per-word frame; no per-word outline channel. |
| 12 | Flip Discoloration | HAVE† | Preset `concat.cc-tpl-flip-discoloration` (717). Colour half impossible; per-word flip needs unbuilt `WordFx::Flip`. |
| 13 | Messy Stack | IMPOSSIBLE | Per-word scattered offsets + rotation; no per-word transform. |
| 14 | Waveform Sweep | HAVE | Preset `concat.cc-tpl-waveform-sweep` (721) + library "Highlight Travel" / "Sing-Along Fill". |
| 15 | Yellow Shell | HAVE | Preset `concat.cc-tpl-yellow-shell` (705). Whole-line yellow plate + Travel — plate does not track the active word (stand-in). |
| 16 | Typing | HAVE | Preset `concat.cc-tpl-typing` (723) + library "Word Typewriter". Per-letter typing impossible — word-level only. |
| 17 | Red Stack | HAVE† | Preset `concat.cc-tpl-red-stack` (706). Stacked drop-in needs unbuilt `stack` knob. |
| 18 | Verbatim Color | IMPOSSIBLE | Colour IS the effect; no per-word colour channel. |
| 19 | Text Cluster | MISSING-PORTABLE | Needs `scatter` knob (not built). `word_group` is a candidate for the grouping half only. |
| 20 | Highlighting | HAVE | Preset `concat.cc-tpl-highlighting` (724) + library "Highlight Travel". Yellow impossible — travelling brighten stand-in. |
| 21 | Beats | HAVE | Preset `concat.cc-tpl-beats` (740) + library "Active Word Pulse". Music-tempo locking not covered (no audio channel). |
| 22 | Big Firm | HAVE | Preset `concat.cc-tpl-big-firm` (741) + library "Word Zoom". |
| 23 | Teleportation | HAVE | Preset `concat.cc-tpl-word-jump` (736, honest name "Word Jump"). |
| 24 | Random Combo | MISSING-PORTABLE | Needs `combo` / `WordFx::Combo` knob (not built). |
| 25 | Clockwise | IMPOSSIBLE | Per-word rotation; no per-word transform. |
| 26 | Main Subject | IMPOSSIBLE | Semantic emphasis word + per-word colour/size; no emphasis picker, no per-word colour/scale. |
| 27 | Underscore | IMPOSSIBLE | No underline animation channel. |
| 28 | Interlace Slide | HAVE | Library "Interlace Slide" (`slide_alt`). No preset — TOML has no `slide_alt` key. |
| 29 | Side Insert | MISSING-PORTABLE | Needs `side` knob, per-word horizontal slide (not built). |
| 30 | Flip | MISSING-PORTABLE | Needs `WordFx::Flip` / `flip` knob (not built); library "Flip" is whole-line only. |
| 31 | Layered Fade | HAVE | Preset `concat.cc-tpl-layered-fade` (737) + library "Word Fade". |
| 32 | 2 Plus 1 | HAVE | Library "2 Plus 1" (`word_group` 2). No preset — TOML has no `word_group` key. |
| 33 | Cross Combo | HAVE | Library "Cross Combo" (`slide_alt`). No preset — TOML has no `slide_alt` key. |
| 34 | Multi Fonts | IMPOSSIBLE | Font swap baked at paint time; no per-frame re-paint path. |
| 35 | Graded Swap | IMPOSSIBLE | Graded colour scale walked word by word; no per-word colour channel. |
| 36 | Shimmer | HAVE | Preset `concat.cc-tpl-shimmer` (726) + library "Shimmer Fade". |
| 37 | Highlight Slide | HAVE† | Preset `concat.cc-tpl-highlight-slide` (716) + library "Highlight Travel". Sliding black bar approximated by travelling highlight; TOML has no wipe/bar key. |
| 38 | Random Paste | MISSING-PORTABLE | Needs `shuffle` knob (not built). |
| 39 | Combo Paste | MISSING-PORTABLE | Needs combined `WordFx` (Pop+Slide on one word; `WordFx` is a single enum today). |
| 40 | Quick Erase | HAVE | Library "Quick Erase" (`reveal_reverse`). No preset — TOML has no `reverse` key. |
| 41 | Bracket Typing | HAVE† | Preset `concat.cc-tpl-bracket-typing` (713). Bracket frame impossible (no per-word frame channel); typing is word-level, not per-letter. |
| 42 | Feather | HAVE | Preset `concat.cc-tpl-feather` (738). Blurred glyph edge impossible — soft-fade reading. |
| 43 | Glitch Shift | HAVE | Preset `concat.cc-tpl-glitch-shift` (727; Jitter stand-in). RGB/channel split impossible. |
| 44 | Expand | HAVE | Preset `concat.cc-tpl-expand` (739) + library "Zoom In" / "Word Zoom". |
| 45 | Line-by-line Discoloration | HAVE† | Preset `concat.cc-tpl-line-discoloration` (714; Travel stand-in). Yellow impossible; `line_step` knob not built. |
| 46 | Karaoke Pop | HAVE† | Preset `concat.cc-tpl-karaoke-pop` (710) + library "Karaoke Word Fill" / "Word Pop" / "Sing-Along Fill". Green impossible — brighten/dim stand-in. |
| 47 | Green Text | HAVE | Preset `concat.cc-tpl-green-text` (704, static green fill style). Travelling-green animation impossible (no per-word colour). |
| 48 | End Color Change | HAVE† | Preset `concat.cc-tpl-end-color-change` (715). Yellow impossible. Whether "end" = last word of caption or of line: still open (Part 4). |
| 49 | Word Zoom | HAVE | Preset `concat.cc-tpl-word-zoom` (725) + library "Word Zoom". |
| 50 | Flashback | HAVE | Preset `concat.cc-tpl-flash-back` (732, honest name "Flash Back"). |
| 51 | Color Change & Zoom | HAVE† | Preset `concat.cc-tpl-color-change-zoom` (719). Yellow impossible. |
| 52 | Word Shrinking | HAVE† | Preset `concat.cc-tpl-word-shrinking` (712). Shrink impossible without per-word scale. |
| 53 | Verbatim Color II | IMPOSSIBLE | Same as Verbatim Color (wider group, same missing channel). |
| 54 | Caption Scroll | HAVE | Preset `concat.cc-tpl-caption-scroll` (728; SlideUp + reveal + Travel). |
| 55 | Twist | HAVE† | Preset `concat.cc-tpl-tilted-line` (745, honest name "Tilted Line"). Whole-line per Part 4; held tilt impossible. |
| 56 | Color Overlay | IMPOSSIBLE | Colour overlay; no per-word colour channel. |
| 57 | Multiline Combo II | MISSING-PORTABLE | Needs `line_step` knob (not built). |
| 58 | Border pop-up Ⅲ | IMPOSSIBLE | Per-word border; no per-word outline channel. (Active word: PURPLE/MAGENTA background.) |
| 59 | Background Fade | MISSING-PORTABLE | Needs `plate_opacity` knob (not built). |
| 60 | Slight Stretch | HAVE | Preset `concat.cc-tpl-slight-stretch` (743) + library "Liquid Stretch". Per-word stretch impossible — whole-line squash stand-in. |
| 61 | Spin and bounce | HAVE | Preset `concat.cc-tpl-spin-bounce` (720; Spin enter + Bounce exit, whole-line). |
| 62 | Word Amplification II | HAVE | Preset `concat.cc-tpl-word-amplify` (729, honest name "Word Amplify") + library "Word Zoom". |
| 63 | Shake left and right | HAVE | Preset `concat.cc-tpl-side-shake` (730, honest name "Side Shake"; Jitter stand-in). Chromatic fringing dropped. |
| 64 | Phrase Zoom in | HAVE | Preset `concat.cc-tpl-phrase-zoom-in` (731) + library "Zoom In". Whole-line zoom stand-in for per-phrase zoom. |
| 65 | Zoom in & Color up | HAVE† | Preset `concat.cc-tpl-zoom-in-color-up` (711). Green impossible. |
| 66 | Copybook | HAVE | Preset `concat.cc-tpl-copybook` (744; handwriting style, Caveat Brush — not an animation). |

§4a subtotal (66 effects): HAVE 43 (of which † stand-ins 14), MISSING-PORTABLE 10, IMPOSSIBLE 13.
(† stand-ins, 14: Spring, Iridescence, Ripple, Flip Discoloration, Red Stack, Highlight Slide, Bracket Typing, Line-by-line Discoloration, Karaoke Pop, End Color Change, Color Change & Zoom, Word Shrinking, Twist/Tilted Line, Zoom in & Color up.)

### 4b. In tab — 96 effects (Part 5 §(c) list; "about 110" was the pass estimate)

"Variant not distinguished" = the base motion exists; the numbered/flavour variant has no separate entry. Name-only = behaviour unobserved in the passes (tile name only).

| CapCut name | Verdict | Evidence / note |
|---|---|---|
| Zoom In | HAVE | `Move::ZoomIn` (`motion.rs:70`); library "Zoom In". |
| Slide Right | HAVE | `Move::SlideRight`; library "Slide Right". |
| Type 1 | MISSING-PORTABLE | Per-letter typewriter; word-level "Word Typewriter" / "Soft Typewriter" exist. Needs per-glyph reveal path. |
| Type 3 | MISSING-PORTABLE | Typewriter variant; same as Type 1. |
| Slide Up | HAVE | `Move::SlideUp`; library "Slide Up". |
| Spin In 1 | HAVE | Library "Spin In"; `Move::Spin`. |
| Wipe Right | HAVE | Library "Wipe Right". |
| Karaoke | HAVE | Library "Karaoke Word Fill". |
| Wipe Up | HAVE | Library "Wipe Up". |
| Wipe Left | HAVE | Library "Wipe Left". |
| Spin In 2 | HAVE | `Move::Spin`; variant 2 not distinguished. |
| Flip and jump | HAVE | Library "Flip Jump". |
| Faulty text | MISSING-PORTABLE | Named faulty-text glitch; closest library "Glitch". One library entry. |
| Dissolve | HAVE | `Move::Fade`. |
| Bounce In | HAVE | Library "Bounce In"; `Move::Bounce`. |
| Spring | HAVE | Library "Spring"; `Move::Elastic`. |
| Blur Wipe Left | IMPOSSIBLE | Real blur; no blur channel in the text-motion path. |
| Ribbon Unroll | MISSING-PORTABLE | Unroll reveal; new Move from wipe/reveal mechanism. |
| Wave in | HAVE | Library "Wave". |
| Dissolve Down | MISSING-PORTABLE | Fade + downward composite; no composite Move. One library entry. |
| Concentrate | MISSING-PORTABLE | Name-only; closest library "Word Gather". |
| Glitch | HAVE | Library "Glitch". |
| Jolt Forward | MISSING-PORTABLE | Stepped forward push; closest library "Text Jolt". New Move. |
| Glitch Merge | MISSING-PORTABLE | Glitch + merge composite; closest library "Glitch". |
| Flutter | MISSING-PORTABLE | No plain Flutter move; library has "Flutter Out"/"Flutter Swing" only. |
| Inhale | MISSING-PORTABLE | Breath-in scale; closest `Cycle::Breathe` / `Move::Squash`. New Move. |
| Channel Shift | IMPOSSIBLE | RGB channel split; no per-glyph channel split. |
| Blue Text Jolt | IMPOSSIBLE | Blue colour IS half the effect; no per-word colour. |
| Pixel Gather | IMPOSSIBLE | Pixelation; no pixelation channel for text. |
| Flip Verbatim | MISSING-PORTABLE | Per-word flip; `WordFx::Flip` unbuilt (B3). |
| Color Glitch | IMPOSSIBLE | Colour + glitch; no per-word colour. |
| Slat Close | HAVE | Library "Slat Close". |
| Random Bounce II | HAVE | Library "Random Bounce"; variant II not distinguished. |
| Star Build | IMPOSSIBLE | Star particles; no particle channel. |
| Glitch Assemble | HAVE | Library "Glitch Assemble". |
| Glitch Jitter | HAVE | Library "Glitch Jitter". |
| Trouble Chromatic Aberration II | IMPOSSIBLE | Chromatic split on glyphs. (Effect package `concat.chromatic-aberration` exists for clips, not for text animation.) |
| Shards Form | IMPOSSIBLE | Shard particles; no particle channel. |
| Sector Restore | MISSING-PORTABLE | Closest library "Sector Reveal". One library entry. |
| Flash 2 | MISSING-PORTABLE | Flash entrance; no Flash move. New Move. |
| Fault Flip | HAVE | Library "Fault Flip". |
| Pop Up | HAVE | `Move::Pop`; library "Pop In". |
| Comb Restore | MISSING-PORTABLE | Closest library "Comb Reveal". One library entry. |
| Glitch Lock | HAVE | Library "Glitch Lock". |
| Chromatic Aberration Tailing | IMPOSSIBLE | Chromatic split on glyphs. |
| Rgb Settle | IMPOSSIBLE | RGB channels on glyphs. |
| Elastic Telescopic II | MISSING-PORTABLE | Telescopic elastic variant; `Move::Elastic` is the cousin. New Move. |
| Pixel Light Up | IMPOSSIBLE | Pixelation. |
| Converge | HAVE | Library "Converge". |
| Blur to the right | IMPOSSIBLE | Real blur. |
| Shining Into | MISSING-PORTABLE | Shine-sweep entrance; closest library "Shimmer Sweep". One entry. |
| Typing Cursor | MISSING-PORTABLE | Typewriter + cursor; word-level typewriter exists, cursor does not. |
| Sparkle Trail | IMPOSSIBLE | Sparkle particles. (Listed twice in Part 5; counted once here, once below as the duplicate listing.) |
| Gold Wings | IMPOSSIBLE | Gold wing decor/particles. |
| Rust Dust Wipe | IMPOSSIBLE | Dust particles (wipe half exists). |
| Flipping | HAVE | Library "Flip"; `Move::Flip`. |
| Crystal Build | IMPOSSIBLE | Crystal particles. |
| Gold Spark Wipe | IMPOSSIBLE | Gold spark particles. |
| Laurel Glow | IMPOSSIBLE | Glow. |
| Verbatim Screw In | MISSING-PORTABLE | Rotation + scale-in composite; no composite Move. |
| Shards Assemble | IMPOSSIBLE | Shard particles. |
| Glitter Gather | IMPOSSIBLE | Glitter particles. |
| Glint Sweep | IMPOSSIBLE | Glint/glow sweep. |
| Random Fall | MISSING-PORTABLE | Random-order fall; `shuffle` knob unbuilt (B3). |
| Spark Bar Rise | IMPOSSIBLE | Spark particles. |
| Orange Sparks | IMPOSSIBLE | Spark particles. |
| Rebound In | MISSING-PORTABLE | Rebound/overshoot entrance; `Move::Bounce` is the cousin. New Move. |
| Prism Assemble | IMPOSSIBLE | Prism colour. |
| Crystal Sweep | IMPOSSIBLE | Crystal particles. |
| Sparkle Trail (2nd listing) | IMPOSSIBLE | Duplicate listing in Part 5; same verdict. |
| Leap In | MISSING-PORTABLE | Leap/jump-in; closest library "Bouncy Jump" / "Text Jump". |
| Bouncing Letters | MISSING-PORTABLE | Per-LETTER bounce; needs per-glyph pose path (reveal is per-word). |
| Star Converge | IMPOSSIBLE | Star particles. |
| Throw Out | HAVE | Library "Throw Out". |
| Gift Light Rise | IMPOSSIBLE | Light particles. |
| Golden Particle | IMPOSSIBLE | Particles. |
| Random Rise | MISSING-PORTABLE | Random-order rise; `shuffle` knob unbuilt. |
| Golden Spark In | IMPOSSIBLE | Spark particles. |
| Stroke Fill | MISSING-PORTABLE | Stroke-drawn fill; closest library "Outline Word Reveal". |
| Two-Step Zoom | MISSING-PORTABLE | Stepped zoom; new Move. |
| Blue Glint Wipe | IMPOSSIBLE | Blue glint colour/glow. |
| Flower Glow | IMPOSSIBLE | Glow. |
| Merging Shadows In | IMPOSSIBLE | Shadow. |
| Spark Gather | IMPOSSIBLE | Spark particles. |
| Glitter Sweep | IMPOSSIBLE | Glitter particles. |
| Star Stream | IMPOSSIBLE | Star particles. |
| Blur to the Left II | IMPOSSIBLE | Real blur. |
| Magnetic Blocks | MISSING-PORTABLE | Blocks snapping together; closest library "Blocks". Per-word block motion. |
| Ice Spark | IMPOSSIBLE | Spark particles. |
| Gold Star Trail | IMPOSSIBLE | Gold star particles. |
| Retro Typer | MISSING-PORTABLE | Typewriter variant; same as Type 1. |
| Star Trail | IMPOSSIBLE | Star particles. |
| Slide Around | MISSING-PORTABLE | Slide + turn composite; no composite Move. |
| Crystal Wipe | IMPOSSIBLE | Crystal particles. |
| Ember Sweep | IMPOSSIBLE | Ember particles. |
| Shard Assemble | IMPOSSIBLE | Shard particles. |

§4b subtotal (96 effects): HAVE 25, MISSING-PORTABLE 28, IMPOSSIBLE 43.

### 4c. Out tab — 67 effects (Part 5 §(c) list; exits not frozen in playback — tile names + matching In effects, per Part 3)

| CapCut name | Verdict | Evidence / note |
|---|---|---|
| Slide Right | HAVE | `Move::SlideRight`; library "Slide Out Right". |
| Slide Left | HAVE | `Move::SlideLeft`; library "Slide Out Left". |
| Spin Out 1 | HAVE | Library "Spin Out"; `Move::Spin`. |
| Sunset | MISSING-PORTABLE | Name-only; behaviour unobserved. One library entry once observed. |
| Vrille | HAVE | Library "Vrille Spin". |
| Clock wipe | MISSING-PORTABLE | Clock-face wipe reveal; no clock- wipe Move. New Move from wipe mechanism. |
| Slingshot | HAVE | Library "Slingshot". |
| Faulty text | MISSING-PORTABLE | As In — named faulty-text glitch; closest library "Glitch". |
| Dissolve | HAVE | `Move::Fade`. |
| Blow Away | HAVE | Library "Blow Away". |
| Bounce Out | HAVE | Library "Bounce Out". |
| Spring | HAVE | Library "Spring" / "Spring Out". |
| Blur Erase Left | IMPOSSIBLE | Real blur. |
| Blur Erase Right | IMPOSSIBLE | Real blur. |
| Wave out | HAVE | Library "Wave Out". |
| Roll Out | HAVE | Library "Roll Out". |
| Ice Rain Fade | IMPOSSIBLE | Ice particles. |
| Golden Dissolve | IMPOSSIBLE | Gold colour. |
| Fly Out | HAVE | Library "Fly Out". |
| Icy Scatter | IMPOSSIBLE | Ice particles. |
| Icy Spark Fade | IMPOSSIBLE | Spark particles. |
| Ice Scatter | IMPOSSIBLE | Ice particles. |
| Dissolve Up | MISSING-PORTABLE | Fade + rise composite; no composite Move. |
| Dilute | MISSING-PORTABLE | Name-only; closest `Move::Fade`. |
| Glitch | HAVE | Library "Glitch". |
| Flutter | MISSING-PORTABLE | As In — no plain Flutter move. |
| Float Up | HAVE | Library "Float Up"; `Cycle::Float`. |
| Exhale | MISSING-PORTABLE | Breath-out; closest `Cycle::Breathe`. New Move. |
| Green Backspace | IMPOSSIBLE | Green colour IS half the effect (backspace = per-letter removal, also unbuilt). |
| Blue Backspace | IMPOSSIBLE | Blue colour IS half the effect. |
| Flip Verbatim | MISSING-PORTABLE | As In — `WordFx::Flip` unbuilt. |
| Neon Collapse | IMPOSSIBLE | Neon glow. |
| Random Bounce II | HAVE | Library "Random Bounce". |
| Ink Print | MISSING-PORTABLE | Ink-print look; no ink mechanism. One library entry. |
| Random Typewriter | MISSING-PORTABLE | Per-letter typewriter out, random order; `shuffle` unbuilt + per-glyph path. |
| Pop Down | HAVE | Library "Pop Down". |
| Chromatic Aberration Tailing | IMPOSSIBLE | Chromatic split on glyphs. |
| Elastic Telescopic II | MISSING-PORTABLE | As In. |
| Dissipate | MISSING-PORTABLE | Fade-scatter; `scatter` knob unbuilt (B3). |
| Shining Out | MISSING-PORTABLE | As Shining Into. |
| Rotate Out | HAVE | Library "Rotate Out". |
| Typing Cursor | MISSING-PORTABLE | As In. |
| Random Flash | HAVE | Library "Random Flash". |
| Abstract Spin | HAVE | Library "Abstract Spin". |
| Gold Shell-Out | IMPOSSIBLE | Gold colour. |
| Laser Cut | IMPOSSIBLE | Laser glow. |
| Trail | HAVE | Library "Trail Fade". |
| Flip Shrink-O | HAVE | Library "Flip Shrink". |
| Throw Back | HAVE | Library "Throw Back". |
| Two-Step Zoom | MISSING-PORTABLE | As In. |
| Blow Up | MISSING-PORTABLE | Scale-up exit; `Move::ZoomIn` is the cousin, no exit preset. |
| Merging Shadows Out | IMPOSSIBLE | Shadow. |
| Blur to the Left II | IMPOSSIBLE | Real blur. |
| Retro Typer | MISSING-PORTABLE | As In. |
| Slide Out | HAVE | `Move::SlideLeft/Right`; library "Slide Out Left/Right/Down". |
| Blur Scrolling | IMPOSSIBLE | Real blur. |
| Flash Scatter | MISSING-PORTABLE | Flash + scatter; `scatter` knob unbuilt. |
| Shrink and Shake | MISSING-PORTABLE | Shrink + jitter composite; no composite Move. |
| Preview Type | MISSING-PORTABLE | Name-only; behaviour unobserved. |
| Knock Out | MISSING-PORTABLE | Name-only; behaviour unobserved. |
| Hyperzoom | HAVE | Library "Hyperzoom". |
| Slide Down | HAVE | `Move::SlideDown`. |
| Jump Back | HAVE | Library "Jump Back". |
| Ink Blurred | IMPOSSIBLE | Blur + ink. |
| Echo Fade-Out | MISSING-PORTABLE | Echo = trailing copies; no trail/echo channel for text. |
| Fade In (listed under Out) | HAVE | `Move::Fade` — fades away, opacity to zero (Part 3). |
| Upside Down | MISSING-PORTABLE | Held 180° end state; `Move::FlipVertical` is the cousin, no held rotation. |

§4c subtotal (67 effects): HAVE 27, MISSING-PORTABLE 23, IMPOSSIBLE 17.

### 4d. Loop tab — 106 effects (Part 5 §(c) list; "about 89" was the pass estimate)

| CapCut name | Verdict | Evidence / note |
|---|---|---|
| Pulse | HAVE | `Cycle::Pulse`. |
| Wave | HAVE | Library "Wave". |
| Wobble | HAVE | Library "Wobble". |
| Neon Flicker | IMPOSSIBLE | Neon colour + glow; flicker half exists (`Cycle::Flicker`) but neon IS the effect. |
| Tremble | HAVE | `Cycle::Jitter` — fine jitter. |
| Color Glitch | IMPOSSIBLE | Colour. |
| Dance | HAVE | Library "Dance". |
| Super Wavy | HAVE | Library "Super Wavy". |
| Random Flash | HAVE | Library "Random Flash". |
| Data Distortion | HAVE | Library "Data Distortion". |
| Green Static | IMPOSSIBLE | Green colour + static. |
| Pink Text Wave | IMPOSSIBLE | Pink colour. |
| Jiggle | HAVE | Library "Jiggle". |
| Wavy Glow | IMPOSSIBLE | Glow. |
| Rose Jitter | IMPOSSIBLE | Rose colour tint. |
| Signal Glitch | HAVE | Library "Signal Glitch". |
| Jiggly | HAVE | Library "Jiggly". |
| Raster Flicker | HAVE | Library "Raster Flicker". |
| Random Bounce | HAVE | Library "Random Bounce". |
| Wobble 2 | HAVE | Library "Wobble 2". |
| Rotate | HAVE | Library "Rotate"; `Cycle::Spin`. |
| Wave 2 | HAVE | Library "Wave 2". |
| Super Wavy 2 | HAVE | Library "Super Wavy 2". |
| Donut | HAVE | Library "Donut Spin". |
| Wobbly Projector 1 | MISSING-PORTABLE | Projector-wobble variant; Wobble is the cousin. New Cycle. |
| Wobble 3 | HAVE | Library "Wobble 3". |
| Wave 3 | HAVE | Library "Wave 3". |
| Pixel Bounce | HAVE | Library "Pixel Bounce". |
| Terminal Cursor | MISSING-PORTABLE | Blinking cursor; no cursor mechanism. |
| Flare | IMPOSSIBLE | Flare glow. |
| Blue Scan Glow | IMPOSSIBLE | Blue + glow. |
| Ink Print | MISSING-PORTABLE | As Out. |
| Dual Flame Glow | IMPOSSIBLE | Flame + glow. |
| Welding Glow | IMPOSSIBLE | Glow. |
| Blue Flame Glow | IMPOSSIBLE | Blue flame glow. |
| Twist | HAVE | Library "Tilted Line" (Twist stand-in, B3). |
| Red Liquid Glow | IMPOSSIBLE | Red + glow. |
| Aqua Glitch | IMPOSSIBLE | Aqua colour. |
| Prism Bounce | IMPOSSIBLE | Prism colour. |
| Color Flame | IMPOSSIBLE | Colour flame. |
| Pink Blue Shake | IMPOSSIBLE | Pink/blue colour + shake. |
| Red Ember Glow | IMPOSSIBLE | Red glow. |
| Amber Glitch | IMPOSSIBLE | Amber colour. |
| Floodlight | IMPOSSIBLE | Light glow. |
| Red Glow Sweep | IMPOSSIBLE | Red glow. |
| Gold Glint Pass | IMPOSSIBLE | Gold. |
| Prism Glitch | IMPOSSIBLE | Prism colour. |
| Scream | MISSING-PORTABLE | Name-only; behaviour unobserved. |
| Blue Ghosting | IMPOSSIBLE | Blue + ghosting. |
| Static Jitter | HAVE | Library "Static Jitter". |
| Teal Warp | IMPOSSIBLE | Teal colour + warp. |
| Shout Out | HAVE | Library "Shout Out". |
| Neon Text Warp | IMPOSSIBLE | Neon + warp. |
| Gold Shine Pass | IMPOSSIBLE | Gold. |
| Current Fault | HAVE | Library "Current Fault". |
| Pixel Jitter | HAVE | Library "Pixel Jitter". |
| Color Scanlines | IMPOSSIBLE | Colour scanlines. |
| Electric Jitter | HAVE | Library "Electric Jitter". |
| Trailing Beating | MISSING-PORTABLE | Trailing copies + beat; no trail channel for text. |
| Silver Glow | IMPOSSIBLE | Silver glow. |
| Satin Glow | IMPOSSIBLE | Glow. |
| Arc Flicker | HAVE | Library "Arc Flicker". |
| Shake | HAVE | Library "Shake"; `Cycle::Jitter`. |
| Burning Outline | IMPOSSIBLE | Burning + outline. |
| Iridescent Glow | IMPOSSIBLE | Iridescence + glow. |
| Shine | HAVE | `Cycle::Shimmer` — brightness shimmer loop. |
| Cyan Flicker | IMPOSSIBLE | Cyan colour. |
| Pink Text Rift | IMPOSSIBLE | Pink colour. |
| Pink Torn Text | IMPOSSIBLE | Pink + torn. |
| Image Overlay | IMPOSSIBLE | Image overlay; no overlay channel for text. |
| Fire Flicker | IMPOSSIBLE | Fire. |
| Flame Streak | IMPOSSIBLE | Flame. |
| Blue Distortion | IMPOSSIBLE | Blue colour. |
| Space Flip III | HAVE | Library "Space Flip". |
| Float | HAVE | `Cycle::Float`; library "Float Up". |
| Heartbeat | HAVE | `Cycle::Heartbeat`. |
| Double Outline | MISSING-PORTABLE | Double-outline loop; stroke exists in presets but no animated outline. |
| Scrolling | HAVE | Library "Scrolling". |
| Font Cycle | IMPOSSIBLE | Font swap baked at paint time (B3). |
| Font Shock | IMPOSSIBLE | Font swap baked at paint time. |
| Text Jump Loop | HAVE | Library "Text Jump". |
| Drift Up | MISSING-PORTABLE | Upward drift loop; `Cycle::Drift` is lateral. New Cycle. |
| Jubilant Loop | HAVE | Library "Jubilant Loop". |
| Resize | HAVE | `Cycle::Pulse` — scale loop. |
| File In | MISSING-PORTABLE | Name-only; behaviour unobserved. |
| Offset Float | HAVE | Library "Offset Float". |
| Throw Down | HAVE | Library "Throw Down". |
| Audio Wave | IMPOSSIBLE | Audio-reactive; no audio channel in text motion. |
| Font Beats | IMPOSSIBLE | Font swap + beat. |
| Flickering Shadows | IMPOSSIBLE | Shadow. |
| Jitter | HAVE | `Cycle::Jitter`; library "Jitter". |
| 3D Text Flip | IMPOSSIBLE | 3D. |
| Flicker | HAVE | `Cycle::Flicker`; library "Flicker". |
| Seaweed Dance | HAVE | Library "Seaweed Dance". |
| Gradually Pull End | MISSING-PORTABLE | Name-only; behaviour unobserved. |
| Oblique Glide | HAVE | Library "Oblique Glide". |
| Warped Beats | HAVE | Library "Warped Beats". |
| Flip Neon | IMPOSSIBLE | Neon. |
| Doodle | MISSING-PORTABLE | Doodle style; no doodle channel. |
| Doodle II | MISSING-PORTABLE | Doodle style; no doodle channel. |
| Jump Pieces | HAVE | Library "Jump Pieces". |
| Blocks | HAVE | Library "Blocks". |
| Converge | HAVE | Library "Converge". |
| Space Type | HAVE | Library "Space Type". |
| Retro Jumps | HAVE | Library "Retro Jumps". |
| VHS | MISSING-PORTABLE | VHS artefact loop on text; clip effect `concat.vhs` exists but does not animate text. |

§4d subtotal (106 effects): HAVE 49, MISSING-PORTABLE 12, IMPOSSIBLE 45.

**§4 TOTAL (335 effects): HAVE 144, MISSING-PORTABLE 73, IMPOSSIBLE 118.**
(4a: 43/10/13; 4b: 25/28/43; 4c: 27/23/17; 4d: 49/12/45. 144+73+118 = 335. ✓)

---

## 5. Text (free-standing layers) — panel specifics

Text and captions are separate browsers in both apps (Part 1 §6). The animation
library is the same one (§4); the text popup has three tabs only — In, Out, Loop —
no Captions tab (Part 5 §(c)).

| # | CapCut item | Verdict | Evidence / note |
|---|---|---|---|
| 1 | Text panel — Templates tab | HAVE | Preset grid (646 text presets, `style-picker.slint`); template pick applies look + motion + reveal (`studio/text.rs:401-448`). |
| 2 | Template categories (Trending, Vision Board🎨, Classic, Hits, B.Duck, Nailoong💛, Free Fire🔥, Icons, Title) | MISSING-PORTABLE | No category curation on presets. Curation only — one category field + chips. Branded categories (B.Duck, Nailoong, Free Fire) are IMPOSSIBLE as content (never copy); counted here once as MISSING-PORTABLE for the curation. |
| 3 | Effects categories (Trending, Black Friday, Christmas🎄, Classic, Hits, B.Duck, Food, Textile Art, Manuscript) | MISSING-PORTABLE | Same — no category curation on text effects. Branded B.Duck content IMPOSSIBLE. |
| 4 | Basic — "Add heading" | HAVE | `Command::AddTextClip` (`studio/placing.rs:493`); title clips. |
| 5 | Basic — "Add body text" | HAVE | Same command, body preset. |
| 6 | Filter chips All / Commercial | MISSING-PORTABLE | Needs the commercial-use flag (§3 row 11) + two chips. |
| 7 | Text vs captions separation | HAVE | Separate panels: Text page vs CaptionsPanel; `Content::Title` vs caption lane look. |
| 8 | Title / lower-third graphics | HAVE | 646 presets include title looks; preset fields cover fill/plate/stroke. |
| 9 | Text animation = caption library, 3 tabs (no Captions tab) | HAVE | Text clips browse the caption-library rows (Stream 8, `text-motion-picker.slint` header); AnimatePanel In/Out/Loop pages (`clip-inspector.slint:3341-3357`). |
| 10 | Text-animation thumbnails ("ABC123", single letter) | IN BUILD #11 | `ui/inspector/text-motion-picker.slint` (untracked) — glyph cards showing "ABC123" animating, same 33 ms timer as MotionCard. |
| 11 | Text animation duration controls | HAVE | AnimatePanel steppers `in-seconds / out-seconds / loop-seconds / loop-amount` (`clip-inspector.slint:3443-3450`). |
| 12 | Text animation "Apply to all" (unchecked) | HAVE | Built in Build #11 part 1 (Stream 18): AnimatePanel footer checkbox, `ClipField.motion-apply-to-all` + batch apply. |

§5 subtotal (12 rows): HAVE 8, IN BUILD #11 1, MISSING-PORTABLE 3.

## 6. Duration + Apply-to-all controls (cross-cutting)

| # | CapCut control | Verdict | Evidence / note |
|---|---|---|---|
| 1 | In/Out motion duration (0.5 s default, settable) | HAVE | Captions: `CaptionAnimation.in-out-duration` (`dialogs/captions.slint:79`). Footage/text: AnimatePanel steppers (`clip-inspector.slint:3443`). |
| 2 | Loop duration (0.5 s default, separate) | HAVE | `CaptionAnimation.loop-duration` (`captions.slint:80`); footage/text `loop-seconds` + `loop-amount`. |
| 3 | Set-before-tile resets to 0.5 s; set-after sticks | HAVE | Footer mirrors re-seed on tile pick (`media-pane.slint:1936-1950` comment: "a tile pick's reset to 0.5 s lands here"). Same rule implemented for footage (Part 5 §(d) rule quoted in `footage_combo.rs`). |
| 4 | Apply to all — captions Basic | HAVE | Built in Build #11 part 1 (Stream 18) — see §3 row 16. |
| 5 | Apply to all — captions Animation | HAVE | Built in Build #11 part 1 (Stream 18) — see §3 row 17. |
| 6 | Apply to all — text animation | HAVE | Built in Build #11 part 1 (Stream 18) — see §5 row 12. |
| 7 | Apply to all — footage animation | HAVE | Built in Build #11 part 1 (Stream 18): AnimatePanel footer checkbox + `motion_apply_targets()` batch apply. |
| 8 | Apply to all — Background | HAVE | `backdrop_apply_to_all` (`studio/backdrop.rs:255`); `Backdrop.apply-to-all()` (`clip-inspector.slint:1259`). |
| 9 | Apply to all — Adjust (each tab) | MISSING-PORTABLE | No adjust apply-to-all in the tree. One batch-apply per Adjust tab. |
| 10 | Apply to all — Filters | MISSING-PORTABLE | No filter apply-to-all. Same batch-apply pattern. |
| 11 | Combination rule (In dominates; no 4-slot merge) | HAVE | One animation per caption (existing model); 4-slot merge dropped per Part 4. Footage presets write slots independently and a later verdict can drop a slot (`footage_presets.rs` header). |
| 12 | Combo + In combine in playback | UNCONFIRMED | Part 5: Spin (Combo) with Slide Right (In) still on — rotation not clearly visible in stills. Cupcat presets set enter + combo together but assume nothing (`footage_combo.rs` header). |

§6 subtotal (12 rows): HAVE 8, MISSING-PORTABLE 3, UNCONFIRMED 1.

---

## 7. Footage animations (video / still clip)

Model: `model::Motion` — `enter / exit / repeat` (`concat-doc/src/model/item.rs:472-478`)
on `clip.picture.motion`; primitives 18 Moves + 11 Cycles (`motion.rs:64,257`).
Footage popup: In / Out / **Combo** — no Loop tab (Combo replaces Loop, Part 5 §(d)).
Duration: one "In and out motion duration" (0.5 s default, set-after-tile sticks);
Cupcat keeps separate in/out steppers + lap/amount for the Combo slot (known difference).

Rules used for the In/Out tables: HAVE only when the name IS one pose primitive's
motion (slide/fade/zoom/spin/pop/drop/rise/flip/swing/squash/bounce/elastic/stomp,
plain). A composite of pose channels, a wipe/mask/iris reveal (the transition
machinery exists — `concat.linear-wipe`, `concat.iris`, `concat.shape-wipe` — but
no footage-entrance path uses it), or a name-only motion = MISSING-PORTABLE.
Anything whose defining visual is particles, glow, colour/tint, blur, 3D, panels/
tiles, clones, per-pixel warp, glass/prism refraction, a graphic object, or a
seasonal/character theme = IMPOSSIBLE. Out exits were not frozen in playback
(Part 5) — Out rows are name-derived.

### 7a. Footage In — 198 entries (Part 5 §(d) list)

| CapCut name | Verdict | Note |
|---|---|---|
| Red Curtains | MISSING-PORTABLE | Curtain reveal; wipe family, no footage-entrance path. |
| Prism Scatter | IMPOSSIBLE | Prism refraction. |
| Fireworks Spark | IMPOSSIBLE | Firework particles. |
| Neon Warp Wipe | IMPOSSIBLE | Neon + warp. |
| Maroon Panels | IMPOSSIBLE | Panels. |
| Pixel Resolve | IMPOSSIBLE | Pixelation. |
| Neon Ring Burst | IMPOSSIBLE | Neon. |
| Prism Shatter | IMPOSSIBLE | Prism. |
| Resonant Diffusion | IMPOSSIBLE | Diffusion blur/glow. |
| Slide Down | HAVE | `Move::SlideDown`. |
| Slide Up | HAVE | `Move::SlideUp`. |
| Slide Right | HAVE | `Move::SlideRight`. Observed in playback (3 s, frame slides in from the left). |
| Slide Left | HAVE | `Move::SlideLeft`. |
| Cable Car Shine | MISSING-PORTABLE | Shine sweep; thumbnail-themed name. |
| Grid Starburst | IMPOSSIBLE | Starburst glow + grid. |
| Blackout Fade | HAVE | `Move::Fade`. |
| Side Slide | HAVE | `Move::SlideLeft` / `SlideRight`. |
| Pixel Glitch | IMPOSSIBLE | Pixelation. |
| Color Settle | IMPOSSIBLE | Colour. |
| Glitch Ripple | IMPOSSIBLE | Ripple warp. |
| Pastel Tunnel | IMPOSSIBLE | Pastel colour + tunnel 3D. |
| Sparkler Bloom | IMPOSSIBLE | Sparkler particles + bloom. |
| Jagged Expand | MISSING-PORTABLE | Stepped expand; new Move. |
| Prism Bulge | IMPOSSIBLE | Prism. |
| Shaky Lens | MISSING-PORTABLE | Shake entrance; stepped displacement. New Move. |
| Voxel Rain | IMPOSSIBLE | Voxel pixelation + rain particles. |
| Helix Strips | IMPOSSIBLE | Strips + helix 3D. |
| Ring Load In | MISSING-PORTABLE | Ring reveal; iris family. |
| Neon Pixel Pop | IMPOSSIBLE | Neon + pixelation. |
| Prism Breakup | IMPOSSIBLE | Prism. |
| Frame Dive In | MISSING-PORTABLE | Dive = zoom + drop composite. |
| Old-time News | MISSING-PORTABLE | Name-only; themed. |
| Concave Expand | IMPOSSIBLE | Concave lens warp (per-pixel). |
| Flag Unfurl | MISSING-PORTABLE | Unfurl reveal; wipe family. |
| Snow Fade In | IMPOSSIBLE | Snow particles. |
| B&W Ripple | IMPOSSIBLE | Ripple warp (grade half exists). |
| Square Bloom | IMPOSSIBLE | Bloom glow. |
| Glass Line Warp | IMPOSSIBLE | Glass refraction warp. |
| Circle Bloom | IMPOSSIBLE | Bloom glow. |
| Blurred Memory | IMPOSSIBLE | Blur. |
| Starry Reveal | IMPOSSIBLE | Star particles. |
| Green Vortex | IMPOSSIBLE | Green colour + vortex warp. |
| Crystal Twinkle | IMPOSSIBLE | Crystal particles. |
| Gentle Fire | IMPOSSIBLE | Fire. |
| Chevron Expand | MISSING-PORTABLE | Chevron wipe shape; wipe family. |
| Cross Wipe | MISSING-PORTABLE | Wipe; no footage-entrance path. |
| Cable Car Wipe | MISSING-PORTABLE | Wipe; thumbnail-themed name. |
| Slit Gate | MISSING-PORTABLE | Slit reveal; wipe family. |
| Blue Rings | IMPOSSIBLE | Blue colour. |
| Pillow Inflate | MISSING-PORTABLE | Inflate = scale swell; new Move. |
| Spiral Unwind | MISSING-PORTABLE | Rotation + scale composite. |
| Circles Align | MISSING-PORTABLE | Circle masks aligning; mask family. |
| Ice Dragon Zoom | IMPOSSIBLE | Ice particles + dragon graphic. |
| Gold Swirl Open | IMPOSSIBLE | Gold colour. |
| Frame Cascade | MISSING-PORTABLE | Name-only; cascade. |
| Virtualscape | MISSING-PORTABLE | Name-only. |
| Snow Gondola | IMPOSSIBLE | Snow particles. |
| Gondola Glitch | MISSING-PORTABLE | Glitch-in; stepped displacement. |
| Streak Swipe | MISSING-PORTABLE | Swipe + motion streak. |
| Rainbow Ripples | IMPOSSIBLE | Rainbow + ripple warp. |
| Spiral Rewind | MISSING-PORTABLE | Rotation composite. |
| Curtain Lift | MISSING-PORTABLE | Curtain reveal; wipe family. |
| Cable Car Dip | HAVE | `Move::Drop` — dip. |
| Fire Portal | IMPOSSIBLE | Fire. |
| Liquid Swirl | IMPOSSIBLE | Liquid warp. |
| Blue Orb Drop | IMPOSSIBLE | Blue orb graphic. |
| Water Arc Wipe | MISSING-PORTABLE | Arc wipe shape; wipe family. |
| Stacking In | MISSING-PORTABLE | Stacked slide-ins; new Move. |
| Frost Splash | IMPOSSIBLE | Frost particles. |
| Panel Slam | IMPOSSIBLE | Panels. |
| Color Line Pop | IMPOSSIBLE | Colour. |
| Glitch Fixed | MISSING-PORTABLE | Glitch-in; stepped displacement. |
| Neon Distortion | IMPOSSIBLE | Neon. |
| Glow Fade In | IMPOSSIBLE | Glow. |
| Snowflake Clear | IMPOSSIBLE | Snowflake particles. |
| Sparklers Flare | IMPOSSIBLE | Sparkler particles. |
| Neon Frame Pull | IMPOSSIBLE | Neon. |
| Woven Block In | IMPOSSIBLE | Blocks. |
| Pixel Distort | IMPOSSIBLE | Pixelation. |
| Comic Panels | IMPOSSIBLE | Panels. |
| Carousel Expand | MISSING-PORTABLE | Rotating-gallery expand; rotation composite. |
| Rgb Pixel Pop | IMPOSSIBLE | RGB + pixelation. |
| Prism Wave In | IMPOSSIBLE | Prism. |
| Magic Shockwave | IMPOSSIBLE | Shockwave warp. |
| Color Ring Zoom | IMPOSSIBLE | Colour. |
| Glitch Flicker | MISSING-PORTABLE | Flicker entrance; opacity-expressible. |
| Spiral Glitch | MISSING-PORTABLE | Rotation + jitter composite. |
| Pull Apart | MISSING-PORTABLE | Split-apart reveal; mask family. |
| Color Glitch | IMPOSSIBLE | Colour. |
| Crystal Merge | IMPOSSIBLE | Crystal. |
| Sparkle Tunnel | IMPOSSIBLE | Sparkles + tunnel 3D. |
| Slide By Slide | MISSING-PORTABLE | Stepped slide; new Move. |
| Ray Spread | IMPOSSIBLE | Ray glow. |
| Glass Scatter | IMPOSSIBLE | Glass refraction. |
| Ghost Throne | IMPOSSIBLE | Graphic overlay. |
| Static Burst | MISSING-PORTABLE | Burst + static flicker; opacity-expressible. |
| Radiant Burst | IMPOSSIBLE | Radiance glow. |
| Spiral Warp | MISSING-PORTABLE | Rotation composite. |
| Piecing Together | IMPOSSIBLE | Tile pieces. |
| Chromatic Pull | IMPOSSIBLE | Chromatic split. |
| Prism Ring Wipe | IMPOSSIBLE | Prism. |
| Color Ring Open | IMPOSSIBLE | Colour. |
| Blizzard Rush | IMPOSSIBLE | Blizzard particles. |
| Digital Static | MISSING-PORTABLE | Static flicker entrance. |
| Glitch Resolve | MISSING-PORTABLE | Glitch-in; stepped displacement. |
| Glitch Fall | MISSING-PORTABLE | Glitch-in; stepped displacement. |
| Warped Flashback | IMPOSSIBLE | Warp. |
| Squash Down | HAVE | `Move::Squash`. |
| Rings Expand | MISSING-PORTABLE | Ring reveal; iris family. |
| Geode Expand | IMPOSSIBLE | Crystal. |
| Ink Melt | IMPOSSIBLE | Ink + melt warp. |
| Ice Shard Split | IMPOSSIBLE | Ice shards. |
| Bright Fade In | HAVE | `Move::Fade`. |
| Ice Cobra Lunge | IMPOSSIBLE | Ice + cobra graphic. |
| Heart Balloons | IMPOSSIBLE | Balloon graphics. |
| Mirror Merge | IMPOSSIBLE | Reflection; no reflection channel. |
| Distortion Snap | IMPOSSIBLE | Distortion warp. |
| Cross Zoom | HAVE | `Move::ZoomIn`. |
| Sparkly Reindeer | IMPOSSIBLE | Reindeer graphic + sparkles. |
| Tilt Zoom Out | MISSING-PORTABLE | Tilt + zoom composite. |
| Slit Expand | MISSING-PORTABLE | Slit reveal; wipe family. |
| Corner Glow | IMPOSSIBLE | Glow. |
| Filter Spawn | MISSING-PORTABLE | Name-only. |
| Poster Paste | MISSING-PORTABLE | Name-only. |
| Red Splash Wipe | IMPOSSIBLE | Red splash graphic. |
| Ocean Rise | MISSING-PORTABLE | Rise + ocean theme; `Move::Rise` is the cousin. |
| Phone Crashout | MISSING-PORTABLE | Name-only. |
| Stripe Opening | MISSING-PORTABLE | Stripe reveal; wipe family. |
| Swoop Down | MISSING-PORTABLE | Curved swoop; new Move. |
| Photo Strip In | IMPOSSIBLE | Film-strip graphic. |
| Clone Trail | IMPOSSIBLE | Clone. |
| Ice Tile Expand | IMPOSSIBLE | Ice + tiles. |
| Map Unfold | MISSING-PORTABLE | Unfold reveal; wipe family. |
| Prism Roll In | IMPOSSIBLE | Prism. |
| Ink Seep-In | IMPOSSIBLE | Ink. |
| Gift Box Pop | IMPOSSIBLE | Gift-box graphic. |
| Photo Corner In | IMPOSSIBLE | Corner curl (3D). |
| Tint Flash | IMPOSSIBLE | Tint colour. |
| Horse Portal | IMPOSSIBLE | Horse graphic + portal. |
| Layer Stack In | MISSING-PORTABLE | Stacked layers slide in; new Move. |
| Ricochet Zoom | MISSING-PORTABLE | Bouncing zoom; new Move. |
| Print Plates In | MISSING-PORTABLE | Plate layers; new Move. |
| Flashlight Shine | IMPOSSIBLE | Flashlight glow. |
| Quick Zoom | HAVE | `Move::ZoomIn`. |
| Hinge Swing In | MISSING-PORTABLE | Edge-pivot swing; `Pose` has no pivot channel. |
| Panel Turn In | IMPOSSIBLE | Panels + 3D turn. |
| Shake Slide | MISSING-PORTABLE | Shake + slide composite. |
| Photo Stack In | MISSING-PORTABLE | Stack slide-in; new Move. |
| Card Fan In | IMPOSSIBLE | Cards + fan 3D. |
| Triangle Trace | MISSING-PORTABLE | Draw-on trace reveal; wipe family. |
| Waves Parting | MISSING-PORTABLE | Parting reveal; mask family. |
| Tilt Zoom In | MISSING-PORTABLE | Tilt + zoom composite. |
| Badge Drop | HAVE | `Move::Drop`. |
| Tile Pop In | IMPOSSIBLE | Tiles. |
| Arcade Heart | IMPOSSIBLE | Arcade graphic + heart. |
| Arc Zoom | MISSING-PORTABLE | Arc-path zoom; new Move. |
| Cube Zoom | IMPOSSIBLE | 3D cube. |
| Chain Lift | MISSING-PORTABLE | Name-only. |
| Tile Assembly | IMPOSSIBLE | Tiles. |
| Card Stack In | IMPOSSIBLE | Cards. |
| Snowflake Spin | IMPOSSIBLE | Snowflake particles. |
| Aqua Ring Wipe | IMPOSSIBLE | Aqua colour. |
| Flip & Stretch | MISSING-PORTABLE | Flip + stretch composite. |
| Card Slide In | MISSING-PORTABLE | Slide + card frame. |
| Wavy Expand | MISSING-PORTABLE | Wavy expand; new Move. |
| Circle Zoom In | MISSING-PORTABLE | Circle mask + zoom; iris family. |
| Scan | MISSING-PORTABLE | Scan-line reveal; wipe family. |
| Receipt Unroll | MISSING-PORTABLE | Unroll reveal; wipe family. |
| Polaroid Fan In | IMPOSSIBLE | Polaroid frames. |
| Pillow Pop In | MISSING-PORTABLE | Inflate/pop; new Move. |
| Hungry Snake | MISSING-PORTABLE | Name-only; slither motion. |
| Curved Rise | MISSING-PORTABLE | Curved-path rise; new Move. |
| Circle Opening | MISSING-PORTABLE | Iris opening; iris family. |
| Sheet Stretch | MISSING-PORTABLE | Stretch; pose stretch channels exist — new Move. |
| Tech Burst | MISSING-PORTABLE | Name-only; burst. |
| Vortex Expand | MISSING-PORTABLE | Rotation + scale composite. |
| Pink Melt In | IMPOSSIBLE | Pink colour + melt warp. |
| Water Rings | IMPOSSIBLE | Water. |
| Doodled Confusion | MISSING-PORTABLE | Name-only; doodle style. |
| Aqua Spiral | IMPOSSIBLE | Aqua colour. |
| Portal Opening | MISSING-PORTABLE | Portal reveal; iris family. |
| Blue Flash | IMPOSSIBLE | Blue colour. |
| Slow Flip-In | HAVE | `Move::Flip` (duration settable). |
| Aqua Halo Pulse | IMPOSSIBLE | Aqua + halo. |
| App Icon Expand | IMPOSSIBLE | App-icon graphic. |
| Energy Ring | IMPOSSIBLE | Energy glow ring. |
| Tetris Down | IMPOSSIBLE | Tetromino block pieces. |
| Teal Ring Grow | IMPOSSIBLE | Teal colour. |
| Liquid Focus | IMPOSSIBLE | Liquid warp + blur. |
| Aqua Ring Pulse | IMPOSSIBLE | Aqua colour. |
| Retro Circus | MISSING-PORTABLE | Name-only; themed. |
| Circle Grows | MISSING-PORTABLE | Circle reveal; iris family. |
| Water Ring Open | IMPOSSIBLE | Water. |
| Laser Draw In | IMPOSSIBLE | Laser glow. |
| Snow Circle | IMPOSSIBLE | Snow particles. |
| Umbrella Open | IMPOSSIBLE | Umbrella graphic. |
| Printer Print | MISSING-PORTABLE | Name-only. |
| Flame Explosion | IMPOSSIBLE | Fire. |

§7a subtotal (198 entries): HAVE 13, MISSING-PORTABLE 73, IMPOSSIBLE 112. (Counted mechanically from the table rows; Part 5d's "~200 incl. None" is 199 incl. None as printed.)

### 7b. Footage Out — 198 entries (Part 5 §(d) list; "~200 incl. None" is 199 incl. None as printed; exits name-derived, not observed in playback)

| CapCut name | Verdict | Note |
|---|---|---|
| Vampire Fangs-O | IMPOSSIBLE | Vampire-fangs graphic. |
| Particle Spray | IMPOSSIBLE | Particles. |
| Spiral Pullback | MISSING-PORTABLE | Rotation composite. |
| Rounded Shrink | MISSING-PORTABLE | Shrink; new Move. |
| Hand Press-O | IMPOSSIBLE | Hand graphic. |
| Block Crumble | IMPOSSIBLE | Blocks. |
| Wavy Pinch | MISSING-PORTABLE | Pinch/squeeze; new Move. |
| Grid Shut | IMPOSSIBLE | Grid panels. |
| Copy Slide-O | MISSING-PORTABLE | Slide; copy half unclear. |
| Slide Down | HAVE | `Move::SlideDown`. |
| Slide Up | HAVE | `Move::SlideUp`. |
| Slide Right | HAVE | `Move::SlideRight`. |
| Slide Left | HAVE | `Move::SlideLeft`. |
| Melting Ink | IMPOSSIBLE | Ink + melt warp. |
| Glitch Frame In | MISSING-PORTABLE | Glitch-in; stepped displacement. |
| Panel Pop Out | IMPOSSIBLE | Panels. |
| Candy Corn-O | IMPOSSIBLE | Candy-corn graphic. |
| Tilt Shrink | MISSING-PORTABLE | Tilt + shrink composite. |
| Pinch Close | MISSING-PORTABLE | Pinch/squeeze; new Move. |
| Lichen Close | MISSING-PORTABLE | Name-only; close = shrink. |
| Drag Swipe-O | MISSING-PORTABLE | Swipe; new Move. |
| Pixel Climb | IMPOSSIBLE | Pixelation. |
| Shadow Swallow | IMPOSSIBLE | Shadow. |
| Tile Shatter | IMPOSSIBLE | Tiles. |
| Dark Closes-I | MISSING-PORTABLE | Fade-to-black + close; new Move. |
| Frame Sweep Out | MISSING-PORTABLE | Sweep; wipe family. |
| Tile Dissolve | IMPOSSIBLE | Tiles. |
| Ink Flow | IMPOSSIBLE | Ink. |
| Grid Fall-Out | IMPOSSIBLE | Grid. |
| Ink Flood | IMPOSSIBLE | Ink. |
| Brushed Wipe | MISSING-PORTABLE | Wipe; wipe family. |
| Ink Curtain | IMPOSSIBLE | Ink. |
| Beam Scan-Out | IMPOSSIBLE | Beam glow. |
| Ink Drip | IMPOSSIBLE | Ink. |
| Ink Block Drip | IMPOSSIBLE | Ink. |
| Ink Line Draw | IMPOSSIBLE | Ink. |
| Heatmap Cut-O | IMPOSSIBLE | Heatmap false-colour. |
| Ink Swirl | IMPOSSIBLE | Ink. |
| Grid Erosion | IMPOSSIBLE | Grid. |
| Spiral Twist | MISSING-PORTABLE | Rotation composite. |
| Unlace Panels | IMPOSSIBLE | Panels. |
| Dice Sweep | IMPOSSIBLE | Dice graphic. |
| Torn Strip Fade | MISSING-PORTABLE | Torn-edge strip wipe; wipe family. |
| Stack Tilt Out | MISSING-PORTABLE | Stack + tilt composite. |
| Love Tile Morph | IMPOSSIBLE | Tiles + heart graphic. |
| Tape Slide Out | MISSING-PORTABLE | Slide; tape is theme. |
| Swing Away | HAVE | `Move::Swing`. |
| Disk Rewind | MISSING-PORTABLE | Rewind; new Move. |
| Bricks Out | IMPOSSIBLE | Brick blocks. |
| Ribbon Break | MISSING-PORTABLE | Ribbon strip break; new Move. |
| Hex Cells Close | IMPOSSIBLE | Hex-cell tiles. |
| Panel Fall Away | IMPOSSIBLE | Panels. |
| Red Laser-Out | IMPOSSIBLE | Red laser. |
| Neon Ring Erase | IMPOSSIBLE | Neon. |
| Static Fade | MISSING-PORTABLE | Static flicker + fade; opacity-expressible. |
| Frequency Waves | IMPOSSIBLE | Wave warp. |
| Venetian Out | MISSING-PORTABLE | Venetian blinds; `concat.blinds` exists as a transition, no footage-exit path. |
| Card Into Slot | IMPOSSIBLE | Cards. |
| Panel Spin Out | IMPOSSIBLE | Panels. |
| Tilt Lift Out | MISSING-PORTABLE | Tilt + lift composite. |
| Paint Splash | IMPOSSIBLE | Paint. |
| Static Erasure | MISSING-PORTABLE | Static + erase wipe. |
| Twist Shrink | MISSING-PORTABLE | Twist + shrink composite. |
| Circle Squeeze | MISSING-PORTABLE | Circle mask + squeeze; iris family. |
| Quit Game | MISSING-PORTABLE | Name-only. |
| Grid Shatter | IMPOSSIBLE | Grid. |
| Laptop Close | IMPOSSIBLE | Laptop graphic. |
| Curtain Pinch | MISSING-PORTABLE | Curtain + pinch; wipe family. |
| Crystal Cosmo | IMPOSSIBLE | Crystal. |
| Circle Spin Out | MISSING-PORTABLE | Circle mask + spin; iris family. |
| Circle Skip Out | MISSING-PORTABLE | Circle mask + skip; iris family. |
| Liquid Spray | IMPOSSIBLE | Liquid. |
| Ash Vision-O | IMPOSSIBLE | Ash particles. |
| Panel Curl Out | IMPOSSIBLE | Panels + curl 3D. |
| Center Pinch | MISSING-PORTABLE | Pinch; new Move. |
| Buckle Collapse | MISSING-PORTABLE | Collapse; new Move. |
| Harsh Heat | IMPOSSIBLE | Heat look. |
| Panel Melt | IMPOSSIBLE | Panels + melt. |
| Corner Shrink | MISSING-PORTABLE | Shrink to a corner; scale + position — new Move. |
| Grid Recede | IMPOSSIBLE | Grid. |
| Scary VHS | MISSING-PORTABLE | VHS artefact exit; clip effect `concat.vhs` exists, not an exit. |
| Panel Collapse | IMPOSSIBLE | Panels. |
| Grid Partition | IMPOSSIBLE | Grid. |
| Cross Extend | MISSING-PORTABLE | Extend = stretch; new Move. |
| Film Notes-Out | MISSING-PORTABLE | Name-only. |
| Ink Grid Fade | IMPOSSIBLE | Ink + grid. |
| Strip Breakup | IMPOSSIBLE | Strips (panels). |
| Ski Jump Launch | MISSING-PORTABLE | Jump launch; new Move. |
| Ringed Vision | MISSING-PORTABLE | Ringed iris; iris family. |
| Press Crush | HAVE | `Move::Squash`. |
| Star Recede | IMPOSSIBLE | Stars. |
| Trapdoor Close | MISSING-PORTABLE | Trapdoor; door family (`concat.doors` exists as a transition). |
| Inkwash Devourer | IMPOSSIBLE | Ink. |
| Pinball Exit | MISSING-PORTABLE | Pinball path; new Move. |
| Circle Breakup | MISSING-PORTABLE | Circle mask breakup; mask family. |
| Ink Splash Out | IMPOSSIBLE | Ink. |
| Torn Fabric Disappearance | MISSING-PORTABLE | Torn-edge wipe; wipe family. |
| Black Bloom | IMPOSSIBLE | Bloom glow. |
| Snow Vortex Out | IMPOSSIBLE | Snow + vortex. |
| Electric Surge | IMPOSSIBLE | Electric glow. |
| Stretch Up-O | MISSING-PORTABLE | Stretch up; new Move. |
| Digital Flicker | MISSING-PORTABLE | Flicker exit; opacity-expressible. |
| Pixel Blackout | IMPOSSIBLE | Pixelation. |
| Signal Breakup | MISSING-PORTABLE | Glitch-out; RGB-split half impossible. |
| Grid Disperse | IMPOSSIBLE | Grid. |
| Pixel Scatter | IMPOSSIBLE | Pixelation. |
| Signal Noise | MISSING-PORTABLE | Noise flicker exit. |
| Pixel Signal | IMPOSSIBLE | Pixelation. |
| Techo Shine | IMPOSSIBLE | Shine glow. |
| Triangle Crush | MISSING-PORTABLE | Triangle mask + crush; mask family. |
| Pixel Fadeout | IMPOSSIBLE | Pixelation. |
| Prism Ray Flare | IMPOSSIBLE | Prism. |
| Shadow Wipe-Out | IMPOSSIBLE | Shadow. |
| Grid Scatter | IMPOSSIBLE | Grid. |
| Horizon Pinch | MISSING-PORTABLE | Pinch; new Move. |
| Light Squeeze | MISSING-PORTABLE | Squeeze; new Move. |
| Curtain Slide | MISSING-PORTABLE | Curtain wipe family. |
| Jagged Ink Wipe | IMPOSSIBLE | Ink. |
| Hole Punch Out | MISSING-PORTABLE | Hole mask punch; mask family. |
| Candle Smoke | IMPOSSIBLE | Smoke particles. |
| Mosaic Fade Out | MISSING-PORTABLE | Mosaic exit; `concat.mosaic` exists as a transition, no footage-exit path. |
| Katana Slice | MISSING-PORTABLE | Slice reveal; mask family. |
| Card Rotate | IMPOSSIBLE | Cards. |
| Data Scanlines | MISSING-PORTABLE | Scanline overlay exit. |
| Panels Shut-In | IMPOSSIBLE | Panels. |
| Spiral Open | MISSING-PORTABLE | Spiral rotation; new Move. |
| Banana Peel Out | IMPOSSIBLE | Banana graphic. |
| Curtain Squeeze | MISSING-PORTABLE | Curtain + squeeze. |
| Wave Column-O | IMPOSSIBLE | Wave warp columns. |
| Laser Converge | IMPOSSIBLE | Laser. |
| Color Scan Down | IMPOSSIBLE | Colour. |
| Panel Pop-O | IMPOSSIBLE | Panels. |
| Laser Scan | IMPOSSIBLE | Laser. |
| Scan Line Down | MISSING-PORTABLE | Scanline sweep; new Move. |
| Glitch Stripes | MISSING-PORTABLE | Glitch-out; stepped displacement. |
| Lens Closed | MISSING-PORTABLE | Lens/iris close; iris family. |
| Bubble Pop | MISSING-PORTABLE | Pop + bubble frame. |
| Curved Spin Out | MISSING-PORTABLE | Curved path + spin; new Move. |
| Frame Pull Back | HAVE | `Move::ZoomOut` — pull back. |
| Polaroid Away | IMPOSSIBLE | Polaroid. |
| Mercury Shrink | MISSING-PORTABLE | Name-only; shrink. |
| Wood Iris Close | MISSING-PORTABLE | Iris close; wood is theme. |
| Donut Roll Out | IMPOSSIBLE | Donut graphic. |
| Pumpkin Rush OUT | IMPOSSIBLE | Pumpkin graphic. |
| Circle Zoom Out | HAVE | `Move::ZoomOut`. |
| Photo Reel Exit | IMPOSSIBLE | Photo-reel graphic. |
| Polaroid Exit | IMPOSSIBLE | Polaroid. |
| Pink Nausea | IMPOSSIBLE | Pink colour. |
| Telescope Out | MISSING-PORTABLE | Zoom-out through a tube; mask family. |
| Polaroid Sink | IMPOSSIBLE | Polaroid. |
| Slit Stretch | MISSING-PORTABLE | Slit mask + stretch. |
| Disc Universe | MISSING-PORTABLE | Name-only. |
| Eyelid Blink | MISSING-PORTABLE | Eyelid mask blink; mask family. |
| Black Wave Rise | MISSING-PORTABLE | Wave-shaped rise; wipe family. |
| Photo Grid Drop | IMPOSSIBLE | Photo-grid tiles. |
| Swoosh | MISSING-PORTABLE | Fast slide; new Move. |
| Rust Dissolve | MISSING-PORTABLE | Dissolve + rust grade. |
| Grid Tiles Shut | IMPOSSIBLE | Grid tiles. |
| Strip Squeeze | MISSING-PORTABLE | Strip mask + squeeze. |
| Pink Paint-Out | IMPOSSIBLE | Pink paint. |
| Ribbon Twist | MISSING-PORTABLE | Ribbon twist; new Move. |
| Liquid Retract | IMPOSSIBLE | Liquid warp. |
| Scale Shut | MISSING-PORTABLE | Scale down to shut; new Move. |
| Polaroid Split | IMPOSSIBLE | Polaroid. |
| Ink Blob Sweep | IMPOSSIBLE | Ink. |
| Dot Grid Vanish | IMPOSSIBLE | Dot-grid overlay. |
| Tri-Cut Out | MISSING-PORTABLE | Three-way split; mask family. |
| Grid Wobble | IMPOSSIBLE | Grid. |
| Contour Erosion | MISSING-PORTABLE | Edge-mask erosion; mask family. |
| Frame Slide Out | HAVE | `Move::SlideLeft` / `SlideRight`. |
| Strip Press-O | MISSING-PORTABLE | Strip + press; new Move. |
| Print Collapse | MISSING-PORTABLE | Collapse; new Move. |
| Spiral Swallow | MISSING-PORTABLE | Spiral rotation; new Move. |
| Print Stack Out | MISSING-PORTABLE | Stack; new Move. |
| Halloween Swallowed | IMPOSSIBLE | Halloween graphic. |
| Snow White Wipe | IMPOSSIBLE | Snow. |
| Jelly Tile Pop | IMPOSSIBLE | Jelly + tiles. |
| Leaf Scatter | IMPOSSIBLE | Leaf particles. |
| Carousel Slide | MISSING-PORTABLE | Carousel slide; new Move. |
| Center Close | MISSING-PORTABLE | Close to centre; new Move. |
| Pointed Swirl | MISSING-PORTABLE | Swirl rotation; new Move. |
| Ripple Spread | IMPOSSIBLE | Ripple warp. |
| Fusion Spin-O | MISSING-PORTABLE | Fusion + spin; new Move. |
| Flower Close | IMPOSSIBLE | Flower graphic. |
| Pie Collapse | MISSING-PORTABLE | Pie-segment collapse; mask family. |
| Ink Stain Wipe | IMPOSSIBLE | Ink. |
| Polaroid Group | IMPOSSIBLE | Polaroid. |
| Twist Close | MISSING-PORTABLE | Twist + close; new Move. |
| Wavy Close | MISSING-PORTABLE | Wavy + close; new Move. |
| Ripple Pull In | IMPOSSIBLE | Ripple warp. |
| Corrosion | MISSING-PORTABLE | Erode-out; mask family. |
| Petal Close | IMPOSSIBLE | Petal particles. |
| Light Scatter | IMPOSSIBLE | Light particles. |
| Circle Contract | MISSING-PORTABLE | Circle contract; iris family. |
| Dynamic Dance | MISSING-PORTABLE | Dance-out; new Move. |
| Cyan Arc Shrink | IMPOSSIBLE | Cyan colour. |
| Glitch Vortex | MISSING-PORTABLE | Glitch + vortex rotation. |
| Jagged Drop | MISSING-PORTABLE | Stepped drop; new Move. |

§7b subtotal (198 entries): HAVE 9, MISSING-PORTABLE 89, IMPOSSIBLE 100. (Counted mechanically from the table rows.)

### 7c. Footage Combo — 197 entries (from `CAPCUT-FOOTAGE-COMBO-MAP.md`, full per-name table there)

- **HAVE — 25 DIRECT** (wired in the Combo tab, `src/crates/concat/src/panes/footage_combo.rs`,
  untracked in-flight file; each writes the existing `repeat` slot through
  `ClipField::MotionCombo`): Pulse Circle, Soft Glimmer, Spin, Panel Slide,
  Wavering Bump, Foil Shimmer, Ripple Settle, Highspeed Slide, Spin Loop,
  Sparkle Shine, Rotate Out, Motion Shake, Rhythmic Zoom, Radiant Pulse,
  Radial Beat, Nanogram Tremor, Vertical Pull, Ripple Shock, Ripple Pulse,
  Pump Closer, Nanogram Shift, Buzz Quake, Dynamic Shake II, Realign Slide,
  Slide Loop. Note: several are partial (e.g. Ripple Settle's travelling ring,
  Rhythmic Zoom's beat-sync, Sparkle Shine's discrete sparkles are NOT
  reproduced — the map says so per row). Spin (Combo) was applied in Part 5
  but its rotation was NOT clearly visible in stills — mapped by name, not
  confirmed playback.
- **MISSING-PORTABLE — 21 NEW-PRIMITIVE** (mapped, implemented: 0 — new Cycle from
  existing pose channels only, engine work for a later stream): Tile Flip,
  Dissonant Slam, Shaky Flash-up, Spin Zoom, Vortex Unwind, Right Turn,
  Twinkle Spiral, Spiral Settle, Glitch Column, Jelly Resistance, Glitch Stripe,
  Cross Squeeze, Rotate Stretch, Liquid Stretch, Swirl Twitch, Flash Flip,
  Pump Blink, Realign Turn, Elastic Whirl, Stretch, Sudden Thrust. (Glitch
  Column / Glitch Stripe: stepped displacement only — the RGB-split half has
  no channel.)
- **UNCONFIRMED — 1**: Show Off (the name describes no motion; Part 5 observed
  no behaviour for it — the Combo map's NOT YET).
- **IMPOSSIBLE — 150**: every other Combo name. Missing channels, grouped:
  glow (incl. neon/laser/beam/halo) ~28, overlay graphics (frames, grids,
  phone, cards, flowers, rockets, umbrellas…) ~25, particles (sparks, fire,
  stars, trails) ~18, mask/split (diamond, slice, divide, panel-split) ~22,
  colour/tint/grade (cyan, gold, pink, rainbow, noir, exposure) ~16,
  per-pixel warp/ripple (water, liquid, vortex, glass) ~14, blur (incl. haze,
  defocus, smear) ~10, 3D (cube, fold, page-flip, card) ~8, clone/replica
  ~7, audio-reactive 1 (Audio Bars Rise), reflection 1 (Soft Reflection),
  shadow 1 (Shadow Flash) — approx. counts by channel family; the exact
  per-name table is in `CAPCUT-FOOTAGE-COMBO-MAP.md`.
- Combo-tab UI: the 25 DIRECT entries only (the map's list). Three Cycles have
  no DIRECT Combo name (Sway, Flicker, Breathe) — a clip wearing one shows no
  Combo tile picked.
- Footage presets (named In+Out+Combo bundles from existing primitives only):
  IN BUILD #11 — `src/crates/concat/src/panes/footage_presets.rs` (untracked),
  via `ClipField::MotionPreset` / `set_footage_preset`. Every preset name is a
  plain description, never a CapCut name.

§7c subtotal (197 entries): HAVE 25, MISSING-PORTABLE 21, IMPOSSIBLE 150, UNCONFIRMED 1.

---

## 8. Effects — 289 entries (from `CAPCUT-EFFECTS-MAP.md`, Stream 9)

Full per-name table: `CAPCUT-EFFECTS-MAP.md` §A (video, 22 categories) and §B
(body, 10 categories). This section rolls it up and translates Stream 9's
verdicts into this table's four: Stream 9 MATCH → HAVE; Stream 9 NO MATCH →
MISSING-PORTABLE, **except** branded/character entries (B.Duck ×10, Nailoong
Printer ×1, Money Blooms/Wind/Falling ×3 = 14), which are IMPOSSIBLE (licensed/
character content — never copy); Stream 9 IMPOSSIBLE → IMPOSSIBLE.

| Group | Entries | HAVE | MISSING-PORTABLE | IMPOSSIBLE |
|---|---|---|---|---|
| Video effects (22 categories) | 202 | 102 | 82 | 18 |
| Body effects (10 categories) | 87 | 0 | 0 | 87 |
| **Total** | **289** | **102** | **82** | **105** |

(Video: Stream 9 counted MATCH 38 / NO MATCH 160 / IMPOSSIBLE 4; the 14 branded
NO MATCH move to IMPOSSIBLE, so 160−14 = 146 MISSING-PORTABLE and 4+14 = 18
IMPOSSIBLE. 38+146+18 = 202. ✓ Build #12 moved 23 NO MATCH entries to HAVE and
Build #13 Stream F moved 41 more, so 102+82+18 = 202. ✓ Body: all 87 IMPOSSIBLE —
person segmentation / face tracking / pose tracking is the missing channel for the
whole tab.)

**All 38 HAVE names** (package in `src/crates/concat-effects/packages/`; every id
verified on disk with a real `effect.wgsl` by Stream 9, §E1):
Throb → `concat.beat-pulse`; Multi-screen Pop, Six Screens, Four Screens,
Cross Split, Multi Split, Multi Photo, Triplet, Trio, 4-in-1 Square →
`concat.split-screen` (tile counts 2/3/4/9 — **no 6-tile layout**, so Six Screens
is partial); Chromatic Pulse, Color Strobe, RGB Punch → `concat.rgb-flash`;
Colorize B&W → `concat.mono` (**behaviour-confirmed**, Part 5: clean grayscale);
Strong Sharpen → `concat.sharpen`; Motion Blur → `concat.motion-blur`;
Old Footage → `concat.old-film` (**behaviour-confirmed**, Part 5: B&W + halftone/
dot grain — `concat.old-film` is faded warm colour + grain + weave/flicker/
scratches, the direct equivalent); Faulty Signal → `concat.glitch`;
Faint Jitter → `concat.shake` (low intensity); Grim Dust → `concat.falling-dust`;
Pulse 2 → `concat.zoom-pulse`; Light Burst, Paparazzi Flash → `concat.flash`;
CRT Flicker → `concat.flicker`; Offcolor Copies, Color Distortion →
`concat.chromatic-aberration`; Vignette Screen → `concat.vignette`;
Leak, Leak 2 → `concat.light-leak`; Film Overlay → `concat.film-grain`;
Fisheye Cutie → `concat.fisheye`; Betamax, Camcorder, 1998 → `concat.vhs`;
Halftone Circle-In → `concat.halftone` (circle-in entrance not included).
20 distinct packages cover the original 38 (split-screen alone covers 10).

**64 more HAVE since the audit — 23 in Build #12, 41 in Build #13 Stream F.**
Build #12: Swing → `concat.swing`; Horizontal Flash → `concat.horizontal-flash`
(2 listings); God Rays → `concat.god-rays` (2 listings); Square Blur →
`concat.square-blur`; Film Frame → `concat.film-frame`; Vignette Flash →
`concat.vignette-flash`; Starburst → `concat.starburst`; Tremor Strobe →
`concat.tremor-strobe`; Jitter Blur → `concat.jitter-blur`; Sliding Mirror →
`concat.sliding-mirror`; Purple Negative → `concat.purple-negative`; TV Crackle →
`concat.tv-crackle`; Thermal Vision → `concat.thermal-vision`; Night Watch →
`concat.night-watch`; Ripples Clear → `concat.ripples` (2 listings); Super-large
Spot → `concat.spotlight`; Shock Shift → `concat.shockwave`; Strange Heatmap →
`concat.thermal-vision` (a heatmap false-colour, which is what the package does).
Build #13 Stream F: Blink Open → `concat.blink-open` (progress-keyed iris reveal);
Rolling Film → `concat.rolling-film`; Spin Unstack → `concat.spin-unstack`;
Snapshot Impact → `concat.snapshot-impact`; Slash Vibration →
`concat.slash-vibration`; Vignette Jitter → `concat.vignette-jitter`; TV Beats →
`concat.tv-beats`; Mosaic Recomposition / Restore / Flattened →
`concat.mosaic-tiles` (one package, three rows); Dispersion Fault →
`concat.dispersion`; Convex Glitch → `concat.convex-glitch`; Chain Twist →
`concat.twist`; Wormhole Grid → `concat.wormhole`; Fluid Shock →
`concat.fluid-shock`; Drop Sway → `concat.drop-sway`; Colorful Twist →
`concat.colourful-twist`; Luminous Whirl → `concat.luminous-whirl`; Trippy Ripples
→ `concat.trippy-ripples`; B&W VHS → `concat.bw-vhs`; DVD → `concat.dvd-look`;
Painting → `concat.painting`; Poison Green → `concat.poison-green`; Pop →
`concat.pop-art`; Film Bleach 4x → `concat.bleach-quad`; Quartet Flash-In →
`concat.quartet-flash`; Alt. B&W → `concat.alt-mono`; Pixel Outline →
`concat.pixel-outline`; Neon Outline → `concat.neon-outline`; CRT Screen →
`concat.crt-screen`; Flood Scanning → `concat.flood-scan`; Beam Wave →
`concat.beam-wave`; Sunray Orbit → `concat.sunrays`; Whiplash → `concat.whiplash`
(3 listings); Monochrome Move → `concat.mono-move`; Dark Cinema →
`concat.dark-cinema` (2 entries); Halo Blur → `concat.halo`; Box-in Swipe →
`concat.box-swipe` (progress-keyed box reveal). 73 distinct packages now cover the
102 HAVE entries. All 64 are original implementations of the named operation — no
CapCut asset, template or behaviour was copied, and no row was marked HAVE on a
transition or audio package (a transition doing something similar stays adjacent,
per the map's rule). What is still missing in §8 is overlays / stickers / frames,
particles, segmentation / face / pose work, 3D pop-out, mesh and motion-vector
warps, and graphic overlays whose semantics are unclear from the name alone.

**Standing difference (not a gap):** CapCut applies an effect by dragging a tile
onto the timeline as a 1–2 s clip on a dedicated effects track; clicking a tile
does NOT apply it. Cupcat applies from the shelf by click. Deliberate.
**Honest limit:** only 2 matches are behaviour-confirmed (Colorize B&W, Old
Footage); the other 36 are name + Cupcat-description matches — Part 5 tested
only 6 effects (Old Footage, Colorize B&W, Whiplash, Square Blur, Film Frame,
Face Glitch), and Whiplash / Square Blur / Film Frame showed no visible change
in stills (motion-only, unconfirmed). "View all" may show more names than the
10-per-row lists — counts are for the listed names only.

## 9. Transitions — 100 entries (Part 5 §(b); 10 categories × 10)

Cupcat side: 68 transition packages (`effect.toml` kind = "transition"), in
catalogue order: `concat.dissolve`, `concat.fade-black`, `concat.blur-dissolve`,
`concat.flash-transition`, `concat.fade-white`, `concat.film-burn`,
`concat.negative-switch`, `concat.superimpose`, `concat.zoom-transition`,
`concat.blink`, `concat.ghost-wipe`, `concat.slide`, `concat.push`, `concat.spin`,
`concat.swirl`, `concat.glitch-transition`, `concat.rgb-split-wipe`,
`concat.linear-wipe`, `concat.iris`, `concat.shape-wipe`,
`concat.light-leak-transition`, `concat.cube`, `concat.whip-pan`, `concat.clock-wipe`,
`concat.zoom-blur-transition`, `concat.light-leak-flash`, `concat.voltage-shrink`,
`concat.glitch-warp`, `concat.glare-sweep`, `concat.cutout-flash`, `concat.flip`,
`concat.shake-transition`, `concat.helix-turn`, `concat.mosaic`, `concat.ripple`,
`concat.doors`, `concat.luma-wipe`, `concat.block-knock`, `concat.strobe-transition`,
`concat.split-apart`, `concat.tilt-swap`, `concat.blinds`, `concat.heat-swipe`,
`concat.tilt-card-swap`, `concat.diagonal-wipe`, `concat.flyover-swap`,
`concat.flip-zoom`, `concat.stretch-wipe`, `concat.disk-spin`,
`concat.wipe-bottom-left`, `concat.card-flick`, `concat.wipe-top-left`,
`concat.wipe-bottom-right`, `concat.heart-wipe`, `concat.torn-wipe`,
`concat.paper-ball-wipe`, `concat.ink-wipe`, `concat.concentric-wipe`,
`concat.expanding-ring`, `concat.wave-wipe`, `concat.arc-sweep`,
`concat.arc-stripe-wipe`, `concat.shutter-slam`, `concat.lunar-cover`,
`concat.woosh`, `concat.kiosk-swap`, `concat.open`, `concat.heat-rush`. 31 at Build
#10; +32 in Build #12 (stretch, split-apart, the four corner wipes, heart, glare,
torn, negative-switch, paper-ball, ink, concentric, expanding-ring, helix, tilt
pair, flyover, flip-zoom, disk-spin, wave, arc pair, shutter, card-flick,
block-knock, strobe, superimpose, cutout-flash, ghost, heat-swipe); +5 in Build #13
Stream F (lunar-cover, woosh, kiosk-swap, open, heat-rush). CapCut's 100 rows: 61
HAVE, 1 MISSING-PORTABLE (Memory 2 — name-only, behaviour unobserved, so no look
was invented for it), 38 IMPOSSIBLE. Application: `Content::Transition(Effect)` as its own
item, or `CutIn` on the incoming clip (`item.rs:57,212,556`);
`apply_transition()` → `place_transition()` (`studio/placing.rs:662-713`).
Behaviour confirmed: dragging a transition onto a join replaces any existing
one; White Flash / Circle 2 observed at the join (mid-transition frames NOT
captured — transitions run ~0.5–1 s). Animated previews: IN BUILD #11
(`transition-card.slint` + `transition_frames.rs`, §21).

| CapCut name | Verdict | Note |
|---|---|---|
| Color Glitch | HAVE | `concat.glitch-transition`. |
| White Flash | HAVE | `concat.flash-transition`. |
| Stretch | HAVE | `concat.stretch-wipe` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Vertical Blur II | IMPOSSIBLE | Blur; no blur transition (blur-dissolve is a dissolve, not a blur wipe). |
| Memory 2 | MISSING-PORTABLE | Name-only; behaviour unobserved. |
| Split | HAVE | `concat.split-apart` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Black Fade | HAVE | `concat.fade-black`. |
| Bottom Left II | HAVE | `concat.wipe-bottom-left` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| CW Swirl | HAVE | `concat.swirl`. |
| Vertical Blur | IMPOSSIBLE | Blur. |
| Circle 2 | HAVE | `concat.iris` — circle/iris wipe, observed at the join (Part 6: growing circle, next clip inside). |
| Strobe | HAVE | `concat.strobe-transition` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Flip II | HAVE | `concat.flip`. |
| Heart | HAVE | `concat.heart-wipe` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Split | HAVE | `concat.split-apart` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Superimpose | HAVE | `concat.superimpose` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Blur | IMPOSSIBLE | Blur. |
| Open | HAVE | `concat.open` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Flip | HAVE | `concat.flip`. |
| Slide | HAVE | `concat.slide`. |
| Glare II | HAVE | `concat.glare-sweep` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Cutout Flash | HAVE | `concat.cutout-flash` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Ripped Outline | HAVE | `concat.torn-wipe` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Negative Switching | HAVE | `concat.negative-switch` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Bubble Blur | IMPOSSIBLE | Blur. |
| Thermal Flash | IMPOSSIBLE | Thermal false-colour. |
| Heat Rush | HAVE | `concat.heat-rush` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Fake Zoom | HAVE | `concat.zoom-transition`. |
| Paper Ball | HAVE | `concat.paper-ball-wipe` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Heat Swipe | HAVE | `concat.heat-swipe` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| B.Duck Dunk | IMPOSSIBLE | Branded character; never copy. |
| B.Duck Berries | IMPOSSIBLE | Branded character; never copy. |
| B.Duck Falling | IMPOSSIBLE | Branded character; never copy. |
| B.Duck Snacks | IMPOSSIBLE | Branded character; never copy. |
| B.Duck Bounce | IMPOSSIBLE | Branded character; never copy. |
| B.Duck Maple | IMPOSSIBLE | Branded character; never copy. |
| B.Duck Zoom | IMPOSSIBLE | Branded character; never copy. |
| B.Duck Walk | IMPOSSIBLE | Branded character; never copy. |
| B.Duck Race | IMPOSSIBLE | Branded character; never copy. |
| B.Duck Pumpkin | IMPOSSIBLE | Branded character; never copy. |
| Gold Fire Wipe | IMPOSSIBLE | Gold fire particles. |
| RGB Motion Echo | IMPOSSIBLE | RGB + echo. |
| Ink Drag | HAVE | `concat.ink-wipe` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Ghost Wipe | HAVE | `concat.ghost-wipe` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Dissolve | HAVE | `concat.dissolve`. |
| Channel Jitter | IMPOSSIBLE | Channel split. |
| Chromatic Shift | IMPOSSIBLE | Chromatic split. |
| Neon Wave Zoom | IMPOSSIBLE | Neon. |
| Dissolve II | HAVE | `concat.dissolve` (variant II not distinguished). |
| Film Grain Blur | IMPOSSIBLE | Blur. |
| Gold Star Wipe | IMPOSSIBLE | Gold stars. |
| RGB Laser Wipe | IMPOSSIBLE | RGB laser. |
| Lunar Cover | HAVE | `concat.lunar-cover` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Concentric Wipe | HAVE | `concat.concentric-wipe` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Glare | HAVE | `concat.glare-sweep` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Voltage Shrink | HAVE | `concat.voltage-shrink` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Halo Pulse Wipe | IMPOSSIBLE | Halo glow. |
| Expanding Ring | HAVE | `concat.expanding-ring` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Glowburst | IMPOSSIBLE | Glow. |
| Glow Line Slide | IMPOSSIBLE | Glow. |
| Santa Hat Drop | IMPOSSIBLE | Seasonal graphic overlay. |
| Diagonal Push | HAVE | `concat.push` (directional push). |
| Helix Turn | HAVE | `concat.helix-turn` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Tilt Swap | HAVE | `concat.tilt-swap` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Bottom Right | HAVE | `concat.wipe-bottom-right` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Iris Open | HAVE | `concat.iris`. |
| Flyover Swap | HAVE | `concat.flyover-swap` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Door Turn | HAVE | `concat.doors`. |
| Top Left | HAVE | `concat.wipe-top-left` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Panel Spread | IMPOSSIBLE | Panel split. |
| Gift Conveyor | IMPOSSIBLE | 3D. |
| Music Box Open | IMPOSSIBLE | 3D. |
| Four Panel Flip | IMPOSSIBLE | Panels + 3D. |
| Ribbon Bow Open | IMPOSSIBLE | 3D / overlay. |
| Glass Break | IMPOSSIBLE | Glass shatter. |
| Card Flip | HAVE | `concat.flip`. |
| Mosaic Dissolve | HAVE | `concat.mosaic`. |
| Panel Hop Swap | IMPOSSIBLE | Panels. |
| Flip & Zoom | HAVE | `concat.flip-zoom` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Kiosk Swap | HAVE | `concat.kiosk-swap` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Zoom Through | HAVE | `concat.zoom-blur-transition`. |
| Disk Backspin | HAVE | `concat.disk-spin` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Sideways Blur | IMPOSSIBLE | Blur. |
| Vertical Slide | HAVE | `concat.slide` (vertical slide variant). |
| Woosh | HAVE | `concat.woosh` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Prism Merge | IMPOSSIBLE | Prism. |
| Color Waves | IMPOSSIBLE | Colour waves. |
| Spiral Turn | HAVE | `concat.swirl`. |
| Mosaic | HAVE | `concat.mosaic`. |
| Wave Strip Wipe | HAVE | `concat.wave-wipe` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Glitch Numbers | HAVE | `concat.glitch-transition`. |
| Tilt Card Swap | HAVE | `concat.tilt-card-swap` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Gold Frame Expand | IMPOSSIBLE | Gold frame. |
| Arc Sweep | HAVE | `concat.arc-sweep` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Blink | HAVE | `concat.blink` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Shutter Slam | HAVE | `concat.shutter-slam` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Card Flick | HAVE | `concat.card-flick` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Block Knock | HAVE | `concat.block-knock` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Space Flip | HAVE | `concat.flip`. |
| Arc Stripe Wipe | HAVE | `concat.arc-stripe-wipe` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |

§9 subtotal (100 entries): HAVE 61, MISSING-PORTABLE 1, IMPOSSIBLE 38. (Counted mechanically from the table rows. Build #12 moved 34 rows MISSING-PORTABLE → HAVE; Build #13 Stream F moved 5 more. Negative Switching was corrected to MISSING-PORTABLE in the audit — invert is a trivial WGSL shader — and is HAVE since Build #12 via `concat.negative-switch`.)

---

## 10. Filters — 97 entries (Part 6 §(c); 10 categories, 9 × 10 + Tools × 7)

Cupcat side: 131 filter packages (`effect.toml` kind = "filter"), shelf
`catalogue_filters` (`studio.rs:765-773`). Mechanism difference (not a gap):
CapCut applies a filter by **dragging** the tile onto the preview; clicking a
tile does nothing. Cupcat applies from the shelf by click. Behaviour observed:
BW 1 = clean grayscale (Part 6); Dunkirk = darker, moodier, desaturated,
high-contrast, still in colour (Part 6); a second filter drag did NOT visibly
replace the first (BW 1 stayed over Amber Street). Filter looks below are
name-only matches unless noted — most CapCut filter names are evocative
("Ma-cat-roni", "Teen Diary") and their looks were not characterised. Every
filter look is portable as one WGSL LUT/grade package — except HD Pet, a pet-tuned
enhance model rather than a look, which is the section's one IMPOSSIBLE row since
Build #13 (see its row).

| CapCut name | Verdict | Note |
|---|---|---|
| Summer Mood | HAVE | `concat.summer-mood` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Fairytale Picnic | HAVE | `concat.fairytale-picnic` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Chestnut Fluff | HAVE | `concat.chestnut-fluff` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Sensual Gloom | HAVE | `concat.sensual-gloom` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Tan | HAVE | `concat.tan` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Ma-cat-roni | HAVE | `concat.ma-cat-roni` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Teen Diary | HAVE | `concat.teen-diary` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Phantom Spring | HAVE | `concat.phantom-spring` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Inception | HAVE | `concat.inception` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Austen Romance | HAVE | `concat.austen-romance` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Italian Summer | HAVE | `concat.italian-summer` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Polar Sparkle | HAVE | `concat.polar-sparkle` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Toasty Xmas | HAVE | `concat.toasty-xmas` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Old Xmas Vogue | HAVE | `concat.old-xmas-vogue` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Regency Gold | HAVE | `concat.regency-gold` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Dusk Stars | HAVE | `concat.dusk-stars` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Pinegreen Night | HAVE | `concat.pinegreen-night` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Teen Diary | HAVE | `concat.teen-diary` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Neon Fire | HAVE | `concat.neon-fire` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Hollywood Past | HAVE | `concat.hollywood-past` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Cream | HAVE | `concat.cream` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Hollywood Past | HAVE | `concat.hollywood-past` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Burgundy | HAVE | `concat.burgundy` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Roman Holiday | HAVE | `concat.roman-holiday` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Pale Mist | HAVE | `concat.pale-mist` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Bronze Highlight | HAVE | `concat.bronze-highlight` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Carbon Summer | HAVE | `concat.carbon-summer` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Antique Exposure | HAVE | `concat.antique-exposure` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Somber Picnic | HAVE | `concat.somber-picnic` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Summer Soda | HAVE | `concat.summer-soda` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Autumn | HAVE | `concat.autumn`. |
| Cold Olive | HAVE | `concat.cold-olive` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Frosty Auburn | HAVE | `concat.frosty-auburn` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Fall Negative | HAVE | `concat.fall-negative` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| May | HAVE | `concat.may` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Airy Teal | HAVE | `concat.airy-teal` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Soft Fall | HAVE | `concat.soft-fall` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Rust Amber | HAVE | `concat.rust-amber` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Gingerbread | HAVE | `concat.gingerbread` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Filmic Red | HAVE | `concat.filmic-red` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Haunted Shade | HAVE | `concat.haunted-shade` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Soft Gray | HAVE | `concat.soft-gray` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Deep Ocean | HAVE | `concat.deep-ocean` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Shade | HAVE | `concat.shade` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Soft Paradise | HAVE | `concat.soft-paradise` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Fuji | HAVE | `concat.fuji` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Fresh Glow | HAVE | `concat.fresh-glow` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Dark Frame | HAVE | `concat.dark-frame` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Retro Fisheye | HAVE | `concat.retro-fisheye` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Clear | HAVE | `concat.clean` — clear. |
| Cold | HAVE | `concat.cool` / `concat.winter-cool` — cold grade. |
| Soft Throwback | HAVE | `concat.soft-throwback` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Soft Mist Blue | HAVE | `concat.soft-mist-blue` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Airy Soft Glow | HAVE | `concat.airy-soft-glow` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Red Tea | HAVE | `concat.red-tea` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Foggy Soft | HAVE | `concat.foggy-soft` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Tokyo Soft | HAVE | `concat.tokyo-soft` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Taro | HAVE | `concat.taro` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Glowing Frame | HAVE | `concat.glowing-frame` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Morning Light | HAVE | `concat.morning-light` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| BW 1 | HAVE | `concat.mono` — **behaviour-confirmed** (Part 6: clean grayscale). |
| Old B&W | HAVE | `concat.mono` / `concat.high-contrast-mono` — B&W family. |
| Street B&W | HAVE | `concat.mono` — B&W. |
| Slate B&W | HAVE | `concat.mono` — B&W. |
| Brown | HAVE | `concat.bronze` / `concat.walnut` — brown tone. |
| B&W Glow | HAVE | `concat.bw-glow` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Gritty B&W | HAVE | `concat.high-contrast-mono` — gritty B&W. |
| Soft B&W | HAVE | `concat.mono` — soft B&W. |
| Fade | HAVE | `concat.fade` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Cool B&W | HAVE | `concat.cool-bw` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Dunkirk | HAVE | `concat.moody` — **behaviour-observed** (Part 6: darker, moodier, desaturated, high-contrast, still in colour). |
| Amber Street | HAVE | `concat.amber-street` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Autumn Film | HAVE | `concat.autumn-film` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Maroon Blur | HAVE | `concat.maroon-blur` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Scent | HAVE | `concat.scent` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Shadow Trail | HAVE | `concat.shadow-trail` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Coastal Cruise | HAVE | `concat.coastal-cruise` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Sun-kissed Drive | HAVE | `concat.sun-kissed-drive` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Inception | HAVE | `concat.inception` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Pastel Pink | HAVE | `concat.pastel-pink` (Build #12). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Film | HAVE | `concat.film`. |
| Halo Fringe Peel | HAVE | `concat.halo-fringe-peel` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Muted Peel | HAVE | `concat.muted-peel` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Vintage Peel | HAVE | `concat.vintage-peel` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| 1980 | HAVE | `concat.retro-70s` — retro decade grade. |
| Cyan-toned Peel | HAVE | `concat.cyan-toned-peel` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Low-key Peel | HAVE | `concat.low-key-peel` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Blue-toned Peel | HAVE | `concat.blue-toned-peel` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| VHS II | HAVE | `concat.vhs`. |
| Muted Sage Peel | HAVE | `concat.muted-sage-peel` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| Enhance | HAVE | Enhance model (Real-ESRGAN 4x, `concat-vision/src/models.rs` `ModelId::Enhance`) — downloads on demand, not bundled. |
| 4K | HAVE | Same Enhance model (4x upscale). |
| HD Upscale | HAVE | Same Enhance model (4x upscale). |
| Quality Restoration | HAVE | Same Enhance model (denoise / de-compress). |
| Night-view Color | HAVE | `concat.night` — opens up low light. |
| HD Cam 2 | HAVE | `concat.hd-cam-2` (Build #13, Stream F). Was MISSING-PORTABLE; the package is an original implementation of the named look. |
| HD Pet | IMPOSSIBLE | Pet-tuned enhance; no pet model. The generic Enhance model (Real-ESRGAN 4x) is not pet-tuned, and a pet-tuned model is a missing channel, not a grade — so this row, the only one in §10 that is an enhancement model rather than a look, moves MISSING-PORTABLE → IMPOSSIBLE (Build #13, Stream F). |

§10 subtotal (97 entries): HAVE 96, MISSING-PORTABLE 0, IMPOSSIBLE 1. (Counted mechanically from the table rows. Build #12 moved 13 rows MISSING-PORTABLE → HAVE; Build #13 Stream F moved 64 more and moved HD Pet to IMPOSSIBLE. Every CapCut filter name now has a Cupcat package except HD Pet.)

---

## 11. Audio — Music / Sound effects

| # | CapCut item | Verdict | Evidence / note |
|---|---|---|---|
| 1 | Music library (16 recommended tracks + category tiles: RECOMMEND, POP, R&B, HEALING, WARM, HIGH TEMPO, PROMISING, MARKETING, TRAVEL…) | IMPOSSIBLE | Licensed music catalogue; Cupcat has no licensed library. (Tracks are described from titles/artists/durations only — the browser transcript does not characterise music.) |
| 2 | Music in-row preview (play + progress slider + bookmark + "+" add) | HAVE | Audio page: click plays through the source preview; "+" lays it at the playhead on the first lane with room, drag lays it where dropped (`panes/sounds.rs`). |
| 3 | Music search + chips (background music, phonk, Happy New Year, tiktok, happy, hip hop, love, sad, funny, rap) | HAVE | Audio page search + shelves (`panes/sounds.rs`: "one payload, `sound:<card>:<name>`, carries any shelf's sound"). |
| 4 | Sound-effects library (recommended list: Magic reveal, Explosion sound, Click_Mouse_Click_02, Male scream, Beep sound, Pop, Woosh, Cheers Yay, Glitch sound, Swish, Audience gasp, Ding, Mouse click, Money Chakin… + categories PERFORMANCE, LAUGH, FIGHT, MECHANICAL, MAGIC, INSTRUMENTAL…) | IMPOSSIBLE | Licensed SFX catalogue; no licensed library in Cupcat. |
| 5 | SFX in-row preview (Woosh 00:01 played once and finished) | HAVE | Same preview mechanism as row 2. |
| 6 | SFX search + chips (vine boom, boom, explosion, woosh, glitch, scream, beep, bruh, gasp, wow) | HAVE | Same search/shelf mechanism as row 3. |
| 7 | Voiceover (no separate Voiceover tab in Audio; voiceover via Text to speech) | HAVE | Voiceover pane exists (`panes/voiceover.rs` — mic recording over the picture); TTS engine exists (`panes/speech.rs:673`, `concat_speech::tts`). The rail tab wiring is the gap (§2b). |
| 8 | Audio panel tabs (Music, Sound effects) | HAVE | Audio page with shelves (`panes/sounds.rs`). |

§11 subtotal (8 rows): HAVE 6, IMPOSSIBLE 2.

## 12. Templates (video, left rail)

| # | CapCut item | Verdict | Evidence / note |
|---|---|---|---|
| 1 | Template categories (~30: For You, Editor's Picks, New Year, Logo reveal, Intro, Outro, Daily VLOG, Travel VLOG, Gaming, Fitness, Collage, Slideshow, Promo, Business 16:9, Course Promo, Student, Christmas, Christmas Promo, Business, Premium, Graduation, Lifestyle, TikTok, Aesthetic, Lyrics, Velocity, Friends, Memes, Effects, Celebrate, Fandom, Christmas) | MISSING-PORTABLE | No category browser; Cupcat has 3 built-ins, uncategorised. Curation only — one category field + chips. |
| 2 | Template tiles with durations (00:05–00:52) | HAVE | Template cards show duration (`panes/templates.rs` page). |
| 3 | Click applies immediately, no preview dialog | HAVE | Applying one lays its steps out at the playhead, in order (`panes/templates.rs` header). |
| 4 | Applied as a self-contained clip ("Template VERSI 2 · 00:18") with "Edit template" | HAVE | Slots become placeholder clips in the bin — stand-ins with no file behind them, named for what belongs there (`panes/templates.rs` header). |
| 5 | Edit-template mode (upload area + "Add 4 videos" placeholders) | HAVE | A slot fills by dragging one of your own files from the bin onto the placeholder clip, or through the `FillSlot` command (`panes/templates.rs` header). |
| 6 | "My templates" (save your own) | IN BUILD #11 | In-flight, partial: "the page's 'My templates' section still only saves this project as one. Opening a saved bundle means a fresh project, and that flow is not wired" (`panes/templates.rs` header; `concat-host` `templates::save` / `templates::instantiate`). |

§12 subtotal (6 rows): HAVE 4, IN BUILD #11 1, MISSING-PORTABLE 1.

## 13. Speed (video clip right rail)

| # | CapCut item | Verdict | Evidence / note |
|---|---|---|---|
| 1 | Normal — Speed slider (1x) + spinbutton | HAVE | Speed ramp model (`speed_ramp.rs`); Normal tab. |
| 2 | Normal — Duration (13.9 s for clip 1) + spinbutton | HAVE | Same ramp model; duration is the clip span. |
| 3 | Normal — Pitch switch | HAVE | `ClipField::PreservePitch` → `clip.sound.keep_pitch` (`studio/inspector.rs:375`). |
| 4 | Normal — Smooth slow-mo switch | IMPOSSIBLE | Optical-flow slow motion: generating intermediate frames. Engine comment: "this engine has no frame [interpolation]" (`clip-inspector.slint:1434`); `speed_ramp.rs:15` ("It is not optical-flow slow motion"). |
| 5 | Curve — 8 preset tiles (None, Custom, Montage, Hero, Bullet, Jump Cut, Flash In, Flash Out) | HAVE | `SPEED_PRESETS` (6) + None + Custom = 8 tiles (`speed_ramp.rs:58-88`, in HEAD); curve-graph icons; `preset_matching` (`speed_ramp.rs:121`). (Part 7 update, 30 Nov 2026) CapCut's own curve tiles are DEAD CLICKS: clicking Montage, then Hero (single click and double-click) does not select or apply the curve — "None" remained highlighted after every click and after closing and reopening the Speed panel; no speed change, clip duration unchanged. Cupcat does better and must keep doing so: the Shape pick DOES apply — verified in code this stream (read-only): `clip-inspector.slint:1413` (`changed(index) => { SpeedRamp.pick-preset(index); root.commit(); }`) → `lib.rs:1605` → `Studio::speed_preset` (`studio/chains.rs:390`) → `speed_ramp::preset_by_index` → `edit_curve_points` writes the preset points onto the clip; the applied preset is reflected back via `preset_index` (`studio/keyframes.rs:60`). Standing rule: curve picks MUST actually apply on pick — never copy CapCut's dead click. (Form difference: Cupcat offers the 8 shapes as a Select list, not 8 tile buttons.) |
| 6 | Curve — Custom curve shaped by hand | HAVE | Custom points, eased (`speed_ramp.rs:103-107` `preset_points`). |
| 7 | Curve — Smooth slow-mo switch | IMPOSSIBLE | Same as row 4. |

§13 subtotal (7 rows): HAVE 5, IMPOSSIBLE 2.

## 14. Mask (Basic panel, "Mask: None")

| CapCut shape | Verdict | Evidence / note |
|---|---|---|
| None | HAVE | Mask absent = no mask (`concat-doc/src/model/effect.rs:134` `MaskShape`; `ClipField::MaskShape`, `inspector.rs:240`). |
| Horizontal | HAVE | `MaskShape::Linear` ("One side of a line through the centre", `effect.rs:135-136`). |
| Mirror | HAVE | `MaskShape::Mirror` ("A band along a line through the centre", `effect.rs:138`). |
| Circle | HAVE | `MaskShape::Circle` (ellipse, `effect.rs:140`). (Part 7 update, 30 Nov 2026) CapCut: APPLIED AND OBSERVED — Basic → Mask → Circle crops the frame to a circle/oval showing only the central region (face and shoulder), the rest black, confirmed in the preview at 00:11:17. Removal quirk: Mask → None → Done did not stick (still read "Circle"); one Ctrl+Z removed it and the preview returned to the full rectangle. |
| Rectangle | HAVE | `MaskShape::Rectangle` (box, corners rounded by roundness, `effect.rs:142`). |
| Heart | HAVE | `MaskShape::Heart` (point down, `effect.rs:144`). |
| Stars | HAVE | `MaskShape::Star` (five-pointed star, point up, `effect.rs:146`). |

§14 subtotal (7 rows): HAVE 7. (Done button + mask controls: `mask_set` flow, `inspector.rs:239-246`.)

(Part 7 update, 30 Nov 2026) All 7 shapes verified as real clip masks in the engine — code check this stream (read-only): `MaskShape::ALL` = Linear, Mirror, Circle, Rectangle, Heart, Star (`src/crates/concat-core/src/mask.rs:42-47`), drawn analytically as a signed distance with a `coverage()` CPU reference and a `uniform()` packed for the compositor (`mask.rs:168,197`), wired to clips via `ClipField::MaskShape` (`studio/masks.rs:183,300`). No gap found; nothing to fix in Build #12 — see §27.

## 15. Keyframes (Basic panel, Transform)

| # | CapCut item | Verdict | Evidence / note |
|---|---|---|---|
| 1 | Diamond (◇) button at the right end of Scale / Position / Rotate rows | HAVE | "one diamond per instant" (`studio/keyframes.rs:656-672`); diamond outline ◇ → filled ◆ when set (`keyframes.rs:108`). |
| 2 | Clicking the Scale diamond adds a keyframe at the playhead (value stays) | HAVE | Same keyframe cluster (`keyframes.rs:138`: "The keyframe cluster's eight rows"). |
| 3 | Move playhead, change value, further keyframe created; value interpolates | HAVE | Keyframe interpolation is the cluster's model (`keyframes.rs`). |
| 4 | Keyframes on Adjust knobs too | HAVE | "and Adjust knob together, one diamond per instant" (`keyframes.rs:656`). |

§15 subtotal (4 rows): HAVE 4.

## 16. Background (video clip right rail; canvas fill behind a clip)

| # | CapCut item | Verdict | Evidence / note |
|---|---|---|---|
| 1 | Colour — picker + black swatch, Recents, Brand Color, Recommended swatches, "Apply to all" | HAVE | `Background` kinds: 0 black, 1 blur, 2 colour, 3 a still (`studio/backdrop.rs:22`); colour kind + `backdrop_apply_to_all` (`backdrop.rs:255`). "Brand Color" swatch needs the brand kit (§1 row 11) — sub-gap, not a separate row. |
| 2 | Blur — four levels (0.0625, 0.375, 0.75, 1) + no-blur option + "Apply to all" | HAVE | `Background::Blur { amount }` (`backdrop.rs:78,196,223`) — continuous softness; the four discrete levels are not distinguished. (Part 7 update, 30 Nov 2026) CapCut: Blur 0.375 APPLIED (tile selected, teal outline) but NO visible change in the editor preview — the canvas around the portrait video remained soft white in the still; the blur of bright, mostly-white footage is not distinguishable from a plain light background in a paused frame. Do not over-promise visibility — see §26 row 6, §27 (doc/UX note, no code). |
| 3 | Pattern — 218 background image/pattern tiles (Christmas, Thanksgiving, Harry Potter houses, textures, snow, clouds, hand-drawn, cherry blossom, water ripples, gradients, Valentine's, New Year's, Halloween, back-to-school, Songkran, news, BG1–BG9) + "Apply to all" | MISSING-PORTABLE | No pattern kind in `Background` (only black/blur/colour/still). Needs a pattern-image library + one new kind. (The 218 tiles are licensed/themed art — an original pattern set would be needed, not CapCut's.) (Part 7 update, 30 Nov 2026) CapCut: Pattern tile (Christmas 16) APPLIED (tile clicked) but NO visible change in the editor preview — the canvas around the portrait video remained white/empty, no Christmas pattern visible. Cleared afterwards with the "no pattern" (circle-slash) tile; the Blur setting was superseded by the Pattern and is not the active background type. Verdict unchanged (MISSING-PORTABLE) — see §26 row 6, §27. |

§16 subtotal (3 rows): HAVE 2, MISSING-PORTABLE 1.

## 17. Smart tools (video clip right rail) + related Enhance/Stabilise

| # | CapCut item | Verdict | Evidence / note |
|---|---|---|---|
| 1 | Retouch ("Use retouch to enhance beauty in various aspects.") | IMPOSSIBLE | Face-targeted beautification; no face detection/tracking model in the tree (`concat-vision` models: Person, Object, Brush, Enhance, Spleeter — no face model). |
| 2 | Remove background ("Remove backgrounds in videos and photos.", Pro badge) | HAVE — DISPUTED (detail) | Cutout system exists: `Cutout` / `CutoutMode::Auto` (`studio/vision.rs:20-21`), `Command::SetClipCutout` (`concat-doc/src/commands/mod.rs`), "Remove background" section in the editor (`ui/editor.slint:342`). See §24 for the model-bundling dispute. (Part 7 update, 30 Nov 2026) In CapCut's web editor Remove background carries a Pro badge and was NOT applied in the pass — Part 7 leaves §24 D1 open (see the note there). Verdict unchanged. |
| 3 | Relight ("Enhance lighting in your videos effortlessly.", Pro badge) | MISSING-PORTABLE | Auto-lighting adjustment; no ML relight model. One auto-exposure/white-balance pass (packages `concat.exposure`, `concat.white-balance` exist as manual controls). (Part 7 update, 30 Nov 2026) Carries a Pro badge in the web editor; not applied in the pass. Verdict unchanged. |
| 4 | AI movement ("Add dynamic camera movements to your videos with AI.") | IMPOSSIBLE | Generative camera motion (depth + inpainting); no such model. (Part 7 update, 30 Nov 2026) Desktop-only in CapCut: clicking opens a small popup whose only action is "Open in desktop app" (not clicked). Verdict unchanged. |
| 5 | Optical flow ("Make your video smoother by generating intermediate...") | IMPOSSIBLE | Frame interpolation; engine has none (`clip-inspector.slint:1434`; `speed_ramp.rs:15`). (Part 7 update, 30 Nov 2026) Desktop-only in CapCut: clicking opens a small popup whose only action is "Open in desktop app" (not clicked). Note: after using Optical flow, the Smart tools rail item reopens the last-used tool rather than the list; the "<" back arrow returns to the list. Verdict unchanged. |
| 6 | Stabilise (Basic panel: switch off; "Reduce image noise" Free switch; "Remove flicker" Free switch) | HAVE | `StabilizeRow` (`clip-inspector.slint:1115`); stabilisation analysis in `studio/vision.rs` ("Cutouts, stabilization and Enhance"). Noise/flicker switches: same row family. |
| 7 | Enhance (upscale / restore) | HAVE | `EnhanceRow` / `EnhancePanel` (`clip-inspector.slint:1127,2652`); Real-ESRGAN model `ModelId::Enhance` (`concat-vision/src/models.rs`) — downloads on demand. |

§17 subtotal (7 rows): HAVE 3, MISSING-PORTABLE 1, IMPOSSIBLE 3.

---

## 17b. Adjust (selected video clip's right-rail Basic panel, "Color adjustment")

CapCut side: popup with three tabs (Basic, HSL, Curves), "Apply to all" at the
bottom of each. Cupcat side: `concat.adjust` package (`effect.toml` — groups
Color / Lightness / Effects / Wheels / Curves) + Wheels/Curves UI
(`clip-inspector.slint:563-595, 3231-3328`).

| # | CapCut item | Verdict | Evidence / note |
|---|---|---|---|
| 1 | Basic — AI color correction (switch, off) | MISSING-PORTABLE | No auto-colour switch. One auto pass (exposure + white-balance from existing packages). |
| 2 | Basic — Color: Saturation | HAVE | `concat.adjust` param `saturation` (`effect.toml:50`). |
| 3 | Basic — Color: Temperature | HAVE | `concat.adjust` param `temperature` (`effect.toml:30`). |
| 4 | Basic — Color: Hue | IN BUILD #11 | `hue` param added in-flight (`effect.toml` diff: new `[[param]] key = "hue"`, −50..50°). |
| 5 | Basic — Lightness: Brightness | HAVE | Param `brightness` (`effect.toml:80`). |
| 6 | Basic — Lightness: Contrast | HAVE | Param `contrast` (`effect.toml:90`). |
| 7 | Basic — Lightness: Shine | MISSING-PORTABLE | No shine param; whites/blacks cover the ends. One param. |
| 8 | Basic — Lightness: Highlight | HAVE | Param `highlights` (`effect.toml:100`). |
| 9 | Basic — Lightness: Shadow | HAVE | Param `shadows` (`effect.toml:110`). |
| 10 | Basic — Effects: Sharpness | HAVE | Param `sharpen` (`effect.toml:140`) — in-flight made it signed (down softens toward a small blur, up crisps). |
| 11 | Basic — Effects: Vignette | HAVE | Param `vignette` (`effect.toml:170`). |
| 12 | Basic — Effects: Fade | HAVE | Param `fade` (`effect.toml:160`). |
| 13 | Basic — Effects: Grain | HAVE | Param `grain` (`effect.toml:150`). |
| 14 | Basic — slider range −50 to +50 (Saturation −100 clamps to −50) | HAVE | Param min/max in `effect.toml` (e.g. saturation −50..50; hue −50..50). |
| 15 | HSL tab — 8 colour swatches (red, orange, yellow, green, cyan, blue, purple, pink) + Hue / Saturation / Lightness sliders per colour | MISSING-PORTABLE | No HSL params. Wheels (lift/gamma/gain, `effect.toml:180-203`) are a different control. One HSL param group + UI. |
| 16 | Curves tab — RGB curves graph editor (Custom selected) | HAVE | Curves params luma/red/green/blue (`effect.toml:213-231`); curves UI (`clip-inspector.slint:3318-3328`). |
| 17 | Curves tab — presets (Lighten, Darken, Fade, Contrast, Cool tone, Warm tone, Vintage) | MISSING-PORTABLE | No curve presets; curves are freeform. One preset list. |
| 18 | Adjust — "Apply to all" (bottom of each tab) | MISSING-PORTABLE | No adjust apply-to-all (§6 row 9 — counted there, not here). |
| 19 | Basic panel — Blend: Mode combobox (default Normal) | MISSING-PORTABLE | No blend-mode field in the model (only per-item opacity, `item.rs:311` `opacity: Animated<f64>`). One field + compositor mode. |
| 20 | Basic panel — Blend: Opacity slider + spinbutton (100) | HAVE | Per-item opacity (`item.rs:311`). |
| 21 | Basic panel — Transform: Scale / Position X/Y / Rotate (+ keyframe diamonds) | HAVE | Transform rows + diamonds (§15). |
| 22 | Basic panel — Mask (None, with ">") | HAVE | §14. |
| 23 | Basic panel — Stabilize (switch off; "Reduce image noise" Free; "Remove flicker" Free) | HAVE | §17 row 6. |

§17b subtotal (22 counted rows; row 18 is counted in §6, not here): HAVE 16, IN BUILD #11 1, MISSING-PORTABLE 5.

---

## 18. Stickers (inside Elements, fourth section)

Cupcat side (in-flight): Stickers page `ui/workspace/stickers.slint` + 15
original PNGs in `ui/assets/stickers/` (`scripts/draw-stickers.py` draws them);
4 plain categories: Calls to action, Reactions, Arrows, Marks. CapCut's sticker
art is licensed — Cupcat's is original, never CapCut's. Sticker tiles in CapCut
are square black tiles (~70×70 px), mostly carrying a small purple diamond
(Pro badge); still images, no auto-play.

| # | CapCut item | Verdict | Evidence / note |
|---|---|---|---|
| 1 | Stickers — Trending category | IN BUILD #11 | Stickers page exists in-flight; CapCut's trending art is licensed (original art instead). |
| 2 | Stickers — Black Friday category | IN BUILD #11 | Same — page exists; art is original. |
| 3 | Stickers — Christmas category | IN BUILD #11 | Same — page exists; art is original. |
| 4 | Stickers — Vision Board category | IN BUILD #11 | Same — page exists; art is original. |
| 5 | Stickers — Classic category | IN BUILD #11 | Same — page exists; art is original. |
| 6 | Stickers — Animal Meme category | IN BUILD #11 | Same — page exists; art is original. |
| 7 | Stickers — Hits category | IN BUILD #11 | Same — page exists; art is original. |
| 8 | Stickers — B.Duck category | IMPOSSIBLE | Branded character art; never copy. |
| 9 | Stickers — Nailoong category | IMPOSSIBLE | Branded character art; never copy. |
| 10 | Stickers — Free Fire category | IMPOSSIBLE | Branded game art; never copy. |
| 11 | Sticker apply — dragging a sticker onto the timeline creates a short (~1–1.5 s) sticker clip on an overlay track | IN BUILD #11 | `placed(id, label)` callback (`stickers.slint:151`); overlay-lane placement is the stickers page's in-flight work. |
| 12 | Sticker clip Basic panel — Transform only (Scale, Position X/Y, Rotate; no Mask, Colour, Blend, Stabilise) | HAVE | Shape Basic matches that shape (`config-pane.slint:299`: "A shape gets Basic and Animation, like a sticker or overlay"). |
| 13 | Whether stickers animate in the preview | HAVE | (Part 7 update, 30 Nov 2026) Was UNCONFIRMED → now HAVE: STATIC on the evidence — a golden sparkler sticker (Trending grid, row 5, column 1) dragged onto the timeline made a short pink sticker clip on the overlay track at ~00:02:16; dragging the same tile onto the preview did nothing. In every frame captured — paused stills at 00:00:07, 00:00:14, 00:01:15, 00:02:16, 00:03:03, 00:03:05, 00:03:10, 00:06:15, 00:11:24, 00:12:25, 00:13:04, and during playback at 00:03:19 — neither the sparkler nor the red "SUBSCRIBE" sticker was visible in the preview; the preview showed only the video frame. CAVEAT IN FULL: the preview did not composite overlay clips into the frames captured in this session — the "Add heading" text, known to be on the timeline, was also absent from the same stills — so "static" is NOT presented as a confirmed property of the sticker file itself. Cupcat stickers are static PNGs, matching the observed presentation; if a sticker file ever proves animated, this row re-opens. |

§18 subtotal (13 rows): HAVE 2, IN BUILD #11 8, IMPOSSIBLE 3, UNCONFIRMED 0. (Part 7: row 13 was UNCONFIRMED → now HAVE.)

## 19. Elements (separate from Stickers)

| # | CapCut item | Verdict | Evidence / note |
|---|---|---|---|
| 1 | Stock videos (click loads → placed at playhead as e.g. 30 s clip; drag also places) | MISSING-PORTABLE | No stock-video catalogue. Placement mechanism exists (media bin); a free-stock catalogue is portable. (CapCut's own stock is licensed — an original/free catalogue would be needed.) |
| 2 | Photos (click inserts at once at playhead as a 5 s clip) | MISSING-PORTABLE | No stock-photo catalogue. Same mechanism + free catalogue. |
| 3 | AI avatars (5 shown: Victoria_Walking_2, Victoria_Holding_phone_2, Victoria_Walking_1, Victoria_Standing_5, Victoria_Standing_4) | IMPOSSIBLE | Cloud generative-video presenter; no local equivalent. (Part 7 update, 30 Nov 2026) Add method CONFIRMED — was UNCONFIRMED → now established: DRAGGING Victoria_Walking_2 onto the timeline does nothing; CLICKING it adds it at once as an overlay clip ("Vic...") on a track above the video track at the playhead (00:16:00); its right rail is AI avatars, Basic, Audio, Animation, Speed. The avatar does NOT appear in the preview until a script is applied/generated; it is a placeholder clip. Generation stays IMPOSSIBLE; the Script/Settings panel structure + click-to-add as overlay clip is the portable half (MISSING-PORTABLE) — see §26 row 2, §27. |
| 4 | Stickers section | IN BUILD #11 | See §18. |
| 5 | Elements panel tabs (all / video / photo / digitalHuman / sticker) | IN BUILD #11 | Partial in-flight: stickers tab exists; video/photo/digitalHuman tabs do not. |

§19 subtotal (5 rows): IN BUILD #11 2, MISSING-PORTABLE 2, IMPOSSIBLE 1.

## 20. Engine, media, previews (cross-cutting)

| # | CapCut item | Verdict | Evidence / note |
|---|---|---|---|
| 1 | Text-to-speech engine (voices for caption/text) | HAVE | `concat_speech::tts::SpeakRequest` (`panes/speech.rs:673`); Kokoro + Pocket TTS bundles (`THIRD_PARTY_NOTICES.md`); voice prefs `studio.prefs.tts_voice` (`panes/speech.rs:642`). Rail tab is the gap (§2b), not the engine. |
| 2 | Media bin — user's space library (Videos, Images, Text presets, Adjustment presets, Stickers, Music) | HAVE | Library pages: Media, Templates, Elements/Stickers, Audio, Text, Captions (`media-pane.slint` rail); user's own files (`panes/media_bin.rs`). |
| 3 | Media import (drag-and-drop files into the space) | HAVE | Bin import; drag-drop onto the window (`panes/sounds.rs` for audio; media bin for files). |
| 4 | Effect/filter/transition/text-effect shelf cards — static, shader-drawn, from one still | HAVE | `cards.rs` (`draw_all`, `Card::of`); 129 bundled cards (`src/crates/concat/cards/*.jpg`); stills now the user's photos (`card-still.jpg`, `motion-still.jpg` swapped in-flight; `EDITION` 2 → 4, `cards.rs`). |
| 5 | Transition animated previews (CapCut tiles play the wipe) | IN BUILD #11 | `ui/inspector/transition-card.slint` + `src/crates/concat/src/transition_frames.rs`: multi-frame cards, `TransitionFrames` global fed from frames on disk. (Build #12 correction, 30 Nov 2026) Transition frames are now BUNDLED — 372 files in `src/crates/concat/cards/frames/` (31 transitions × 12) via `build.rs` — so a fresh install plays them; a complete 12-frame disk set from a card round is preferred when present. |
| 6 | Footage-animation preview shows the clip's own thumbnail (CapCut shows the actual video frame animating) | IN BUILD #11 | `motion-picker.slint` modified in-flight; "Stream 4 owns that card's image input" (`text-motion-picker.slint` header). Fallback stays `motion-still.jpg`. |
| 7 | Caption-row per-word preview (reveal/highlight shown, not just whole-line motion) | IN BUILD #11 | Stream 5's in-flight work ("the per-word preview inside CaptionAnimRow is Stream 5's work", `dialogs/captions.slint` header comment). |
| 8 | Effects multi-moment cards (motion for time-based effects: pulse, beat, glitch, shimmer) | MISSING-PORTABLE | Same multi-frame mechanism as row 5, for the beat/pulse/glitch family only (prep map step 7, optional last). |
| 9 | Card redraw — all 129 cards + 4 missing cards from the new stills | IN BUILD #11 | `EDITION` 2 → 4 (`cards.rs` diff); new bundled cards `concat.caption-reveal.jpg`, `concat.diagonal-wipe.jpg`, `concat.flip.jpg`, `concat.shake-transition.jpg` (untracked); new stills `title-still.jpg`, `transition-still.jpg`, `captions-still.jpg`. |

§20 subtotal (9 rows): HAVE 4, IN BUILD #11 4, MISSING-PORTABLE 1.

---

## 21. Counts per verdict

| Section | Rows | HAVE | IN BUILD #11 | MISSING-PORTABLE | IMPOSSIBLE | UNCONFIRMED | UNSTUDIED |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1. Left sidebar | 11 | 7 | 2 | 2 | 0 | 0 | 0 |
| 2. Right rails | 19 | 14 | 2 | 1 | 1 | 0 | 1 |
| 3. Captions system | 30 | 22 | 0 | 7 | 0 | 1 | 0 |
| 4. Caption animations (In/Out/Loop/Captions) | 335 | 144 | 0 | 73 | 118 | 0 | 0 |
| 5. Text panel specifics | 12 | 8 | 1 | 3 | 0 | 0 | 0 |
| 6. Duration + Apply-to-all | 12 | 8 | 0 | 3 | 0 | 1 | 0 |
| 7. Footage animations (In/Out/Combo) | 593 | 47 | 0 | 183 | 362 | 1 | 0 |
| 8. Effects | 289 | 102 | 0 | 82 | 105 | 0 | 0 |
| 9. Transitions | 100 | 61 | 0 | 1 | 38 | 0 | 0 |
| 10. Filters | 97 | 96 | 0 | 0 | 1 | 0 | 0 |
| 11. Audio | 8 | 6 | 0 | 0 | 2 | 0 | 0 |
| 12. Templates (video) | 6 | 4 | 1 | 1 | 0 | 0 | 0 |
| 13. Speed | 7 | 5 | 0 | 0 | 2 | 0 | 0 |
| 14. Mask | 7 | 7 | 0 | 0 | 0 | 0 | 0 |
| 15. Keyframes | 4 | 4 | 0 | 0 | 0 | 0 | 0 |
| 16. Background | 3 | 2 | 0 | 1 | 0 | 0 | 0 |
| 17. Smart tools | 7 | 3 | 0 | 1 | 3 | 0 | 0 |
| 17b. Adjust | 22 | 16 | 1 | 5 | 0 | 0 | 0 |
| 18. Stickers | 13 | 2 | 8 | 0 | 3 | 0 | 0 |
| 19. Elements | 5 | 0 | 2 | 2 | 1 | 0 | 0 |
| 20. Engine, media, previews | 9 | 4 | 4 | 1 | 0 | 0 | 0 |
| **TOTAL** | **1,589** | **562 (35.4%)** | **21 (1.3%)** | **366 (23.0%)** | **636 (40.0%)** | **3 (0.2%)** | **1 (0.1%)** |

**Part 7 delta (30 Nov 2026):** HAVE 374→375 (+1: §18 stickers, row 13 was UNCONFIRMED → HAVE);
UNCONFIRMED 5→3 (−2: §2 Overlay → UNSTUDIED, §18 stickers → HAVE); UNSTUDIED 0→1 (+1: §2
Overlay). IN BUILD #11, MISSING-PORTABLE and IMPOSSIBLE unchanged. Total rows unchanged at 1,589.

**Part-1 correction (30 Nov 2026):** HAVE 375→382 (+7), MISSING-PORTABLE 554→547 (−7): §3 rows
16–17, §5 row 12 and §6 rows 4–7 (animation-panel Apply-to-all) were built in Build #11 part 1
(Stream 18) but the table still said "No control" — corrected to HAVE with the part-1 note.
Total rows unchanged at 1,589.

**Build #13 delta (Stream F, 2 Dec 2026):** HAVE 382→562 (+180: §8 +64, §9 +39,
§10 +77); MISSING-PORTABLE 547→366 (−181: the 180 above, plus HD Pet §10 →
IMPOSSIBLE); IMPOSSIBLE 635→636 (+1: HD Pet). IN BUILD #11, UNCONFIRMED and
UNSTUDIED unchanged. Total rows unchanged at 1,589.

Reading the total honestly: the caption system is the stronghold (§3: 20/30 HAVE;
§4: 144/335 HAVE — the 240-entry library plus 43 Captions-tab presets). Footage
animation is the thinnest (§7: 47/593 HAVE — CapCut's footage In/Out lists are
~200 names each, mostly particles/glow/3D/masks). Effects sit at 102/289 HAVE
with 82 portable packages left. Filters are done: 96/97 HAVE, the one exception
HD Pet, a pet-tuned enhance model rather than a look. Transitions are nearly done:
61/100 HAVE, one name-only row left (Memory 2). The 21 IN BUILD #11 rows are the
in-flight work (Stickers page, Templates page, Combo tab, footage presets,
animated transition cards, text glyph cards, per-word caption preview,
clip-thumbnail plumbing, Adjust Hue, card redraw, label fixes).

## 22. Prioritised MISSING-PORTABLE list — smallest first

Top 10 (smallest first). Each names the file(s) it would touch. The rest follow,
grouped, with counts.

| # | Item | What it takes | Files |
|---|---|---|---|
| 1 | Apply-to-all — animation panels (captions Basic + Animation, text, footage) | DONE in Build #11 part 1 (Stream 18) — footer checkbox + batch apply per panel. Kept here as the audit trail; only Adjust/Filters batch-apply (item 2) remains missing. | `ui/dialogs/captions.slint`, `ui/workspace/media-pane.slint`, `ui/inspector/clip-inspector.slint`, `panes/captions.rs`, `studio/inspector.rs` |
| 2 | Apply-to-all — Adjust + Filters | Same batch-apply pattern, per tab. | `clip-inspector.slint`, `studio/inspector.rs`, `studio/placing.rs` |
| 3 | Caption Split / Merge, caption-aware | Two caption-list commands (split divides timing, halves keep full text; merge concatenates). Generic `SplitClips` exists. | `panes/captions.rs`, `concat-doc/src/commands/` |
| 4 | .ass / .lrc caption import | Two parsers on the `srt.rs` pattern; import filter widens from `.srt` only. | `src/srt.rs`, `panes/captions.rs` |
| 5 | Text-to-speech rail tab (caption/text clips) | Tab wiring only — TTS engine exists (Kokoro/Pocket, `SpeakRequest`). | `ui/workspace/config-pane.slint`, `panes/speech.rs` |
| 6 | Commercial-use flag + All/Commercial chips | One metadata flag on fonts/presets + two chips. | Preset metadata, `style-picker.slint`, `media-pane.slint` |
| 7 | Caption shortcuts: Split sentence (Enter), Text wrap (Ctrl+Enter) | Two caption-list shortcuts. | `panes/captions.rs` |
| 8 | Adjust small items: Shine param, AI color correction, Curves presets | One param + one auto pass + one preset list. | `concat.adjust/effect.toml`, `effect.wgsl`, `clip-inspector.slint` |
| 9 | HSL tab + Blend Mode | One HSL param group + UI; one blend-mode field + compositor mode. | `concat.adjust/effect.toml`, `concat-doc/src/model/item.rs` |
| 10 | Captions-tab missing knobs | TOML keys first (`wave`, `slide_alt`, `word_group`, `reverse` — unlocks Ripple II + preset keys for Interlace Slide, Cross Combo, 2 Plus 1, Quick Erase), then knobs (`line_step`, `scatter`, `side`, `shuffle`, `plate_opacity`, `flip`, `combo`). | Preset TOML schema + `presets.rs` parser, `panes/captions.rs`, `concat.caption-reveal` shader params |

The rest, grouped (counts from the tables above):
- **Filters: DONE** — 77 ported (13 in Build #12, 64 in Build #13 Stream F); 1 IMPOSSIBLE (HD Pet, pet-tuned enhance model). 0 remaining. Files: `src/crates/concat-effects/packages/concat.*/`.
- **Transitions: 1 remaining (Memory 2, name-only)** — 34 ported in Build #12, 5 in Build #13 Stream F. Same directory.
- **Footage In/Out new Moves: 73 + 89 = 162** — each a new `Move` from pose channels (+ picker label + i18n key). Files: `concat-core/src/motion.rs`, `clip-inspector.slint`, `media-pane.slint`, `locales/en.json`.
- **Combo new primitives: 21 Cycles** — new `Cycle`s from pose channels only. Files: `concat-core/src/motion.rs`, `panes/footage_combo.rs`.
- **Effects: 82 packages remaining** — 23 ported in Build #12, 41 in Build #13 Stream F. One WGSL package each (motion looks, grades, combined halves like Vignette+Flash). Same packages directory. (Excludes the 14 branded + body items, which are IMPOSSIBLE.)
- **Text animation composites: ~40** — the MISSING-PORTABLE rows of §4b–4d that are composites of existing Moves/Cycles or per-letter/per-word mechanisms (typewriter variants, Dissolve Down/Up, Random Fall/Rise, Flash Scatter, Echo Fade-Out, Double Outline, Doodle). Files: `panes/captions.rs` (library entries) + `motion.rs`.
- **Transcript panel** — editable transcript from whisper segments. Files: new panel + `panes/speech.rs`, `concat_speech::transcribe`.
- **Brand kit** — saved brand presets (colours/fonts/logo) + picker. Files: new store + `media-pane.slint`.
- **Caption translation** — one online provider call (Volctrans-style). Files: new translation module + `panes/captions.rs`.
- **Background Pattern library** — one new `Background` kind + a pattern-image set (original art, not CapCut's 218). Files: `studio/backdrop.rs`, `clip-inspector.slint`.
- **Stock video/photo catalogue** — mechanism exists (media bin); a free-stock catalogue is the work. Files: `panes/media_bin.rs` + catalogue data.
- **Template / text categories** — curation fields + chips on existing presets/templates. Files: `panes/templates.rs`, `style-picker.slint`, `media-pane.slint`.
- **Effects multi-moment cards** — multi-frame cards for the beat/pulse/glitch family. Files: `concat-host/src/cards.rs`, `transition_frames.rs` pattern.
- **Relight (as auto-lighting)** — one auto-exposure/white-balance pass. Files: `concat.adjust` / new auto-light pass.

## 23. IMPOSSIBLE list — with reasons (the honest-no list)

Grouped by the missing channel. Counts are the table counts per group.

1. **Per-word colour channel (reveal renderer)** — the largest single text-animation
   block: Verbatim Color, Verbatim Color II, Color Overlay, Graded Swap, Main
   Subject (colour half), Rotational Color Cast (colour half), the Border
   pop-ups' active-word backgrounds, Yellow Shell/Highlighting/Karaoke Pop/
   End Color Change/Color Change & Zoom/Word Shrinking/Zoom in & Color up
   colour halves (all shipped as brighten stand-ins, † in §4a), and the
   colour-named In/Out/Loop entries (Color Glitch, Blue Text Jolt, Green/Blue
   Backspace, Neon Flicker, Pink Text Wave, Green Static, Aqua/Amber/Cyan/
   Pink/Red/Teal colour entries, Font Cycle's colour half). Reason: the reveal
   shader can only brighten ×1.3 / dim to 0.45 alpha per word; there is no
   per-word colour channel. (CapCut has no user-facing highlight-colour
   control either — the colours are fixed per effect — but CapCut renders
   them and Cupcat cannot.)
2. **Per-word transform / frame / scale** — Messy Stack, Clockwise,
   Border pop-up Ⅱ/Ⅲ, Border Pops Up (per-word frame), Bounce Out per-word
   exit, Word Shrinking per-word scale, Flip Discoloration per-word flip
   (colour half also impossible), Bouncing Letters per-letter bounce
   (needs per-glyph poses). Reason: no per-word transform channel; reveal
   gates arrival only.
3. **Font swap baked at paint time** — Multi Fonts, Font Cycle, Font Shock,
   Font Beats. Reason: no per-frame re-paint path.
4. **Underline animation channel** — Underscore (Captions tab).
5. **Particles / glow / light** — the bulk of footage In/Out (§7: 212 of 396),
   Combo (glow ~28 + particles ~18 of 150), effects Sparkle/Decor/Light
   categories, transitions (Gold Fire Wipe, Glowburst, Halo Pulse Wipe…).
   Reason: no particle system, no glow/bloom channel in the motion path.
   (Bloom exists as a clip effect — `concat.bloom-pulse` — but not as a
   motion/combo channel.)
6. **Real blur in the motion/transition path** — Blur Wipe Left, Blur to the
   right/left, Blur Erase Left/Right, Blur Scrolling, Ink Blurred, Vertical
   Blur I/II, Bubble Blur, Film Grain Blur, Sideways Blur, Combo blur entries
   (Zoom In Blur, Twirl Blur, Tilted Blur, Bulging Blur, Blur To Clear,
   Un-Smear, Grainy Blur, Defocus Flare, Hazy Wobbly), Feather's blurred
   glyph edge. Reason: no blur channel in the text-motion or transition
   path. (Blur EXISTS as a clip effect — `concat.gaussian-blur`,
   `concat.motion-blur` — the gap is blur *as* an entrance/transition.)
7. **3D / panel-split / per-pixel warp / masks** — footage In/Out panels,
   cubes, folds, curtains-as-3D, glass/prism refraction, liquid/water warps,
   ripple warps, transitions (Panel Spread, Four Panel Flip, Gift Conveyor,
   Music Box Open, Glass Break, Ribbon Bow Open), Combo (cube/fold/page-flip/
   panel-split/mask entries). Reason: no 3D, panel-split, warp or mask
   channel in the motion path. (Wipes exist as transitions — the wipe *family*
   is MISSING-PORTABLE; 3D/panel-split is not.)
8. **Person / face / pose segmentation & tracking** — all 87 Body effects,
   Pet Big Eye Mosaic / Cute Twins / Pet Mitosis / Pet Outline, Flex Cloning,
   Retouch (face-targeted beautification), AI movement (generative camera
   motion — also needs depth + inpainting). Reason: no face detection, no
   pose tracking, and no body-effect pipeline consuming person masks.
   (Person masks DO exist — see §24 dispute 2 — but no effect consumes them.)
9. **Frame interpolation (optical flow)** — Smooth slow-mo (Normal + Curve),
   Optical flow smart tool. Reason: the engine generates no intermediate
   frames (`clip-inspector.slint:1434`; `speed_ramp.rs:15`).
10. **Audio-reactive motion** — Audio Wave (Loop), Audio Bars Rise (Combo),
    Beats tempo-locking (Captions tab — the pop exists, the tempo lock does
    not). Reason: no audio channel in the motion path.
11. **Licensed / branded content (never copy)** — B.Duck (effects 10,
    transitions 10, stickers 1 category), Nailoong (effect 1, sticker
    category), Free Fire (sticker category, text-template category), Money
    Blooms/Wind/Falling, licensed music catalogue (16 recommended tracks +
    categories), licensed SFX catalogue, CapCut's stock video/photos, CapCut's
    template assets, CapCut's 218 Background Pattern tiles, Victoria AI
    avatars. Reason: third-party IP; original replacements are the only route.
12. **Cloud generative video** — AI avatars (presenter video), AI movement
    (generative camera motion, also in 8). Reason: no local model; needs a
    cloud generative-video service.
13. **Shadow / reflection / clone channels** — Merging Shadows In/Out, Shadow
    Swallow, Shadow Wipe-Out, Flickering Shadows, Soft Reflection, Clone
    Trail, Replica Slide, Clone Array, Quicky Array, Copy Pop-Up, Spawn
    Stack, Failed Mitosis. Reason: no shadow, reflection or subject-clone
    channel.
14. **Seasonal / graphic overlays as effects** — Santa Hat Drop, Sparkly
    Reindeer, Pumpkin Rush OUT, Halloween Swallowed, Snow White Wipe (snow),
    Umbrella Open, Horse Portal, Teapot Zoom, Crown Zoom, Rocket Reveal.
    Reason: graphic-object overlays are not a channel Cupcat has (stickers
    are the start of one — §18 — but not these objects).

## 24. DISPUTED items — both claims recorded, code-checked

### D1. Remove background — is a model bundled?

- **Stream 11's claim:** ML models exist, including Person / Robust Video
  Matting — Remove background is portable.
- **Stream 13's claim:** Remove background is IMPOSSIBLE — "no model bundled".
- **Code check (this stream):** both are half-right. `concat-vision/src/models.rs`
  lists the models as **"downloaded rather than compiled in"** — Person (Robust
  Video Matting on MobileNetV3), Object (IS-Net), BrushEncoder/Decoder
  (SlimSAM), Enhance (Real-ESRGAN), Spleeter — each one ONNX file in
  `<app data>/cutout-models/`, fetched from Concat's own mirror. BUT
  `THIRD_PARTY_NOTICES.md:240` states: "Remove background runs four models,
  none of which ship inside the app **except the first**: Google's MediaPipe
  Selfie Segmentation (Apache-2.0)… **compiled into the `concat-vision`
  crate**." And the feature itself works: `Cutout` / `SetClipCutout`
  (`studio/vision.rs`, `concat-doc/src/commands/mod.rs`), "Remove background"
  section in the editor (`ui/editor.slint:342`).
- **Resolution:** HAVE (feature works). Stream 11 is right that the models
  exist (RVM et al.); Stream 13 is right that RVM etc. are **not bundled**
  (downloaded on demand); Stream 13 is wrong that *no* model is bundled —
  MediaPipe Selfie Segmentation is compiled in. No stream's absolute claim
  stands as written.
- **(Part 7 update, 30 Nov 2026 — corrected)** Part 7 adds no evidence either way
  (Remove background is Pro-badged in CapCut's web editor and was not applied) and
  does NOT reopen this dispute: the code check above already resolved it — MediaPipe
  Selfie Segmentation is compiled into `concat-vision` and the feature works
  (`Cutout` / `SetClipCutout`).

### D2. Body effects — "Cupcat has no person segmentation" (Stream 9 §B)

- **Stream 9's claim:** "Cupcat has no person segmentation, no face tracking
  and no pose tracking. So the whole tab is blocked by the same missing channel."
- **Code check (this stream):** person segmentation DOES exist — MediaPipe
  Selfie Segmentation compiled into `concat-vision`, plus downloadable RVM
  (`models.rs` `ModelId::Person`). What does NOT exist is a **body-effect
  pipeline that consumes a person mask** (outlines, clones, auras, trails
  anchored on the figure) and there is genuinely **no face-tracking or
  pose-tracking model** in `models.rs`.
- **Resolution:** the Body-effects verdicts (IMPOSSIBLE, all 87) STAND, but the
  reason is corrected: not "no segmentation" — segmentation exists as a mask
  source — but "no body-effect stage, no face tracking, no pose tracking".
  A future body-effect stage could build on the existing masks; the tracking
  half would still need new models.

### Resolved while checking (not disputed, recorded so they are not re-litigated)

- **Captions-tab count:** Part 3 "~69 entries" vs Part 4 "67 tiles" — resolved
  by Stream B3's recount: 66 effects + None (`CAPTIONS-TAB-COVERAGE.md`).
- **In/Out/Loop counts:** pass estimates (~110 / ~70 / ~89) vs the printed
  lists — resolved by counting the printed lists: In 97 incl. None (96
  effects), Out 68 incl. None (67 effects), Loop 107 incl. None (106 effects).
- **Footage In/Out counts:** "~200 incl. None" each — resolved: 199 incl.
  None each (198 effects each) as printed.
- **Filters count:** "10 × 10" — resolved: 97 entries (Tools has 7).
- **Spin (Combo) rotation:** Part 5 "not clearly visible in stills" vs Part 6
  working note "the man in the brown jacket appeared upside down in it —
  confirming the Spin (Combo) animation… rotates the footage continuously" —
  resolved: continuous rotation confirmed; in-flight test pins it
  (`motion.rs` diff: `spin_turns_all_the_way_round_every_lap`, 0→360° per lap).

## 25. UNCONFIRMED items + pass-7 note (RESOLVED 30 Nov 2026)

| # | Item | Why unconfirmed | Part 7 outcome (30 Nov 2026) |
|---|---|---|---|
| 1 | Overlay panel (contextual rail item) | Part 6: "NOT deep-dived." No `Overlay` concept in `concat-doc` model. | **UNSTUDIED** — could not be opened: rail item rendered off-screen in the narrow 839 px window ("not_visible" on every click); toolbar icon opened no panel. Contents unknown. See §26 row 1, §2e. |
| 2 | Presets batch-apply scope | Part 1: "Whether a Presets style applies to every caption or only the selected one was not conclusively established." | **Still UNCONFIRMED** — Part 7 did not cover this (not in the loose-ends pass). Open. |
| 3 | Whether stickers animate | Part 6 §(a): "Whether some stickers are animated (e.g. the sparkler) is NOT established" — no watched full playback. | **HAVE (static on the evidence)** — sparkler + SUBSCRIBE stickers visible in no captured frame, paused or during playback; WITH the compositing caveat in full (preview did not composite overlay clips, so "static" is not a confirmed property of the sticker file itself). See §18 row 13, §26 row 3. |
| 4 | AI-avatar add method | Part 6 §(b): clicking placed nothing; drag vs script/voice setup step NOT confirmed. | **CONFIRMED** — clicking adds at once as an overlay clip at the playhead; dragging does nothing. Script/Settings panel structure inventoried (Pro-badged Apply). Generation stays IMPOSSIBLE; panel structure is MISSING-PORTABLE. See §19 row 3, §26 row 2. |
| 5 | Combo + In combine in playback | Part 5: Spin (Combo) with Slide Right (In) still on — rotation not clearly visible in stills. | **Still UNCONFIRMED** — Part 7 did not cover this (not in the loose-ends pass). Open. |

**Pass-7 RESOLVED (report landed 30 Nov 2026 ~21:15 PKT, pass 6, 20:48–21:15 PKT):**
applying a Curve preset — CapCut's tiles are dead clicks ("None" stays highlighted;
Cupcat's Shape pick DOES apply, verified in code — see §13 row 5, §27); applying a
Mask shape — Circle APPLIED AND OBSERVED (frame cropped to a circle, rest black;
see §14); applying a Background option — Blur 0.375 and Pattern Christmas 16 both
applied but with NO visible change in the editor preview (see §16); applying a
Smart tool — none could be applied in the web editor (Remove background + Relight
Pro-badged; Optical flow + AI movement desktop-only; see §17); Brand kit — single
trial-gated card, no assets listed (see §1 row 11); text-to-speech — popup
inventoried, 9 licensed voices (Adam, Bill Jones, Cowboy Bob, Josh, Myra, Valentino,
Natasha, Scarlett, Michael); Cupcat's TTS engine is HAVE, the gap is the rail tab +
voice catalogue (see §2b, §20 row 1). All nine Part 7 items now carry a verdict in
§26. Items 2 and 5 above stay UNCONFIRMED — Part 7 did not test them.

## 26. Part 7 (loose ends) — verdict updates

Part 7 report landed 30 Nov 2026 ~21:15 PKT (pass 6, 20:48–21:15 PKT, 27 min,
signed-in session, project "202611301740"). One row per Part 7 item; Background
is one row because the pass applied one Blur and one Pattern, but the two halves
carry different Cupcat verdicts, stated separately in the row. No Part 7 item
is left UNCONFIRMED.

| # | Part 7 item | Verdict | Reason (honest) |
|---|---|---|---|
| 1 | Overlay panel | UNSTUDIED | Could not be opened in the session: the rail item rendered off-screen in the narrow 839 px window ("not_visible" on every click) and the toolbar icon (overlapping-rectangles, "Overlay" tooltip) opened no panel. Contents unknown — nothing invented. This is a layout/access limitation in the session, NOT evidence the panel does not exist. No `Overlay` concept exists in `concat-doc`; Cupcat overlays are clips on upper lanes (§2e). |
| 2 | AI-avatar add method + Script/Settings panel | MISSING-PORTABLE (panel structure; generation IMPOSSIBLE) | Click adds at once as an overlay clip at the playhead; drag does nothing (Part 7 §(b)). Placed clip's panel: Script tab (textbox "Enter your script in English", default "Hey, good to see you", 20/1000 characters; voice/language combobox; "Split to captions"; "Apply to all"; Pro-badged Apply) + Settings tab (Appearance, Frame Full body / Half body / Close up / Circle frame, Remove-background switch, "Apply to all", Pro-badged Apply); the avatar is a placeholder until a script is applied/generated. Text-clip AI avatars picker: 20 characters (Victoria, Dan, Eve, Aria, Kai, Mia, Eric, Dom, Refa, Justin, Yozi, Grace, Shark, Camila, Maia, Esther, Pedro, Mido, Julia, Alena) + poses (Standing / Sitting / Walking / Holding phone) + Christmas variants, "Add" Pro-badged. Portable half: the panel structure + click-to-add as an overlay clip, using the user's own media — no cloud generation. Generation itself stays IMPOSSIBLE (§2b, §19 row 3). |
| 3 | Whether stickers animate | HAVE | Static on the evidence: a golden sparkler sticker (Trending grid, row 5, column 1) dragged onto the timeline made a short pink sticker clip on the overlay track at ~00:02:16; dragging the same tile onto the preview did nothing. In every frame captured — paused stills at 00:00:07, 00:00:14, 00:01:15, 00:02:16, 00:03:03, 00:03:05, 00:03:10, 00:06:15, 00:11:24, 00:12:25, 00:13:04, and during playback at 00:03:19 — neither the sparkler nor the red "SUBSCRIBE" sticker was visible in the preview; the preview showed only the video frame. CAVEAT IN FULL: the preview did not composite overlay clips into the frames captured in this session — the "Add heading" text, known to be on the timeline, was also absent from the same stills — so "static" is NOT presented as a confirmed property of the sticker file itself. Cupcat stickers are static PNGs, matching the observed presentation; if a sticker file ever proves animated, this row re-opens. |
| 4 | Speed Curve preset (Montage / Hero) | HAVE | CapCut side: clicks (single + double) do NOT select or apply a curve — "None" remained highlighted after every click and after closing and reopening the Speed panel; no speed change, clip duration stayed 00:24:15. Cupcat side: the Shape pick DOES apply — verified in code this stream (§27). Standing rule: Cupcat's curve picks MUST actually apply on pick — do better than CapCut, never copy the dead click. (Form difference: Cupcat offers the 8 shapes as a Select list, not 8 tile buttons.) |
| 5 | Mask shape (Circle) | HAVE | CapCut: Circle APPLIED AND OBSERVED — the video frame is cropped to a circle/oval, showing only the central circular region (the man's face and shoulder) with the rest of the frame black, confirmed in the preview at 00:11:17. Removal quirk: Mask → None → Done did not stick (Mask still read "Circle"); one Ctrl+Z removed it and the preview returned to the full rectangle. Cupcat: all 7 shapes are real clip masks in the engine — verified in code this stream (§27). |
| 6 | Background Blur (0.375) + Pattern (Christmas 16) | HAVE (Blur) / MISSING-PORTABLE (Pattern) | Both APPLIED in CapCut (Blur tile selected, teal outline; Pattern tile clicked) but NEITHER showed a visible change in the editor preview: the canvas around the portrait video remained soft white (Blur) / white-empty (Pattern) — no Christmas pattern was visible. Blur 0.375 on bright, mostly-white footage is not distinguishable from a plain light background in a paused frame. Do not over-promise visibility. Cupcat: the Blur kind exists (`Background::Blur { amount }`); the Pattern kind does not — needs a pattern-image library + one new kind (original art, not CapCut's 218 licensed tiles). The Pattern was cleared afterwards with the "no pattern" tile; Blur was superseded by Pattern and is not the active background type. |
| 7 | Smart tools (apply one) | IMPOSSIBLE (in part) | NO smart tool could be applied in the web editor. Optical flow ("Make your video smoother by generating intermediate frames.") + AI movement ("Add dynamic camera movements to your videos with AI.") are desktop-only — clicking either opens a small popup whose only action is "Open in desktop app" (not clicked): IMPOSSIBLE (no frame interpolation; no generative camera-motion model). Remove background + Relight carry a purple-diamond Pro badge and were not applied — their existing verdicts stand unchanged: Remove background HAVE — DISPUTED (§24 D1, still open), Relight MISSING-PORTABLE (auto-lighting pass). Retouch was not opened. (Note: after using Optical flow, the Smart tools rail item reopens the last-used tool rather than the list; the "<" back arrow returns to the list.) |
| 8 | Brand kit | MISSING-PORTABLE (out of Build #12 scope) | Single card: "Brand kit — Keep your brand consistent across every video. Explore Brand Kit free during free trial." + one teal "Create" button. No brand assets, colours, fonts or logos are listed — creating a kit is gated behind the free trial ("Create" not clicked, to avoid starting a trial or Pro flow). Cupcat deliberately excludes it as a trial upsell (§1 row 11); portable as saved brand presets, but OUT OF SCOPE for Build #12 — not in §27. |
| 9 | Text-to-speech (text clip rail) | MISSING-PORTABLE | Popup with a Category combobox (Trending); voices on the Basic tab — Adam, Bill Jones, Cowboy Bob, Josh, Myra, Valentino, Natasha, Scarlett, Michael; tabs Basic and Custom Free; a "Commercial use" switch; a "Sync speech and text" checkbox; "Customize voice — Instantly create a voice with a 5 – 30s recording" (coach-mark tooltip dismissed, no recording started); "Apply to all". No speech was generated. CapCut's 9 voices are licensed — NOT portable as-is. Cupcat's TTS engine is HAVE (Kokoro + Pocket, §20 row 1); the gap is the rail tab + a voice catalogue of Cupcat's own voices. |

## 27. Build #12 scope list (Part 7 + §22 carry-over)

### Code checks (this stream, read-only — no work needed)

- **SpeedPanel curve tiles — VERIFIED: curve tiles apply on click.** The Shape
  pick path is fully wired: `clip-inspector.slint:1413` (`changed(index) => {
  SpeedRamp.pick-preset(index); root.commit(); }`) → `lib.rs:1605`
  (`ramp.on_pick_preset` → `state.speed_preset(index)`) →
  `Studio::speed_preset` (`studio/chains.rs:390`: None clears the curve, Custom
  starts a level curve, any other tile calls `speed_ramp::preset_by_index`) →
  `edit_curve_points` (`chains.rs:291`) writes the preset points onto the clip
  through the echo/commit path. The applied preset is reflected back into the
  panel via `preset_index` (`studio/keyframes.rs:60`,
  `ramp.set_active_preset(speed_ramp::preset_index(&points))`), so the picked
  shape stays highlighted. No fix needed — the §27 standing rule is only to
  keep it this way (never copy CapCut's dead click, §26 row 4).
- **Mask shapes — VERIFIED: all 7 shapes exist as real clip masks in the
  engine.** `MaskShape::ALL` = Linear, Mirror, Circle, Rectangle, Heart, Star
  (`src/crates/concat-core/src/mask.rs:42-47`, plus None = 7 rows in §14),
  drawn analytically as a signed distance with a `coverage()` CPU reference and
  a `uniform()` packed for the compositor (`mask.rs:168,197`), wired to clips
  via `ClipField::MaskShape` (`studio/masks.rs:183,300`) and the `mask_set` flow
  (`studio/inspector.rs:239-246`). No fix needed.

### Scope list — smallest first

| # | Item | Origin | Files it would touch | One-line cost |
|---|---|---|---|---|
| 1 | Background visibility note | Part 7 (§26 row 6) | Doc/UX note only (Background panel help text / this table) | No code — state plainly that Blur/Pattern may show no visible change on bright footage; do not over-promise. |
| 2 | Text-to-speech rail tab | Part 7 (§26 row 9) + §22 #5 | `ui/workspace/config-pane.slint`, `panes/speech.rs` | Tab wiring only — TTS engine (Kokoro/Pocket, `SpeakRequest`) already exists; needs Cupcat's own voice catalogue, not CapCut's 9 licensed voices. |
| 3 | Apply-to-all — animation panels (captions Basic + Animation, text, footage) | §22 #1 | `ui/dialogs/captions.slint`, `ui/workspace/media-pane.slint`, `ui/inspector/clip-inspector.slint`, `panes/captions.rs`, `studio/inspector.rs` | DONE in Build #11 part 1 (Stream 18) — kept as audit trail, not Build #12 scope. |
| 4 | Apply-to-all — Adjust + Filters | §22 #2 | `clip-inspector.slint`, `studio/inspector.rs`, `studio/placing.rs` | Same batch-apply pattern, per tab. |
| 5 | Caption Split / Merge, caption-aware | §22 #3 | `panes/captions.rs`, `concat-doc/src/commands/` | Two caption-list commands (split divides timing, halves keep full text; merge concatenates). |
| 6 | .ass / .lrc caption import | §22 #4 | `src/srt.rs`, `panes/captions.rs` | Two parsers on the `srt.rs` pattern; import filter widens from `.srt` only. |
| 7 | Commercial-use flag + All/Commercial chips | §22 #6 | Preset metadata, `style-picker.slint`, `media-pane.slint` | One metadata flag on fonts/presets + two chips. |
| 8 | Caption shortcuts: Split sentence (Enter), Text wrap (Ctrl+Enter) | §22 #7 | `panes/captions.rs` | Two caption-list shortcuts. |
| 9 | AI-avatar Script/Settings panel structure | Part 7 (§26 row 2) | `ui/workspace/media-pane.slint`, new `src/crates/concat/src/panes/avatars.rs`, `studio/placing.rs` | New panel (Script + Settings tabs) + click-to-add as an overlay clip at the playhead, using the user's own media only — no cloud generation. |
| 10 | Adjust small items: Shine param, AI color correction, Curves presets | §22 #8 | `concat.adjust/effect.toml`, `effect.wgsl`, `clip-inspector.slint` | One param + one auto pass + one preset list. |
| 11 | HSL tab + Blend Mode | §22 #9 | `concat.adjust/effect.toml`, `concat-doc/src/model/item.rs` | One HSL param group + UI; one blend-mode field + compositor mode. |
| 12 | Captions-tab missing knobs | §22 #10 | Preset TOML schema + `presets.rs` parser, `panes/captions.rs`, `concat.caption-reveal` shader params | TOML keys first (`wave`, `slide_alt`, `word_group`, `reverse`), then knobs (`line_step`, `scatter`, `side`, `shuffle`, `plate_opacity`, `flip`, `combo`). |
| 13 | Background Pattern library | Part 7 (§26 row 6) + §22 grouped | `studio/backdrop.rs`, `clip-inspector.slint` | One new `Background` kind + an original pattern-image set (not CapCut's 218 licensed tiles). |
| 14 | Relight (as auto-lighting) | §22 grouped | `concat.adjust` / new auto-light pass | One auto-exposure/white-balance pass from existing packages. |
| 15 | Transcript panel | §22 grouped | New panel + `panes/speech.rs`, `concat_speech::transcribe` | Editable transcript from whisper segments (engine already exists). |
| 16 | Stock video/photo catalogue | §22 grouped | `panes/media_bin.rs` + catalogue data | Mechanism exists (media bin); a free-stock catalogue is the work. |
| 17 | Template / text categories | §22 grouped | `panes/templates.rs`, `style-picker.slint`, `media-pane.slint` | Curation fields + chips on existing presets/templates. |
| 18 | Effects multi-moment cards | §22 grouped | `concat-host/src/cards.rs`, `transition_frames.rs` pattern | Multi-frame cards for the beat/pulse/glitch family only. |
| 19 | Bulk packages (largest) | §22 grouped | `src/crates/concat-effects/packages/concat.*/`, `concat-core/src/motion.rs`, `panes/captions.rs`, `panes/footage_combo.rs` | Filters 78 LUT/grade packages; Transitions 40 packages; Footage In/Out 162 new Moves; Combo 21 new Cycles; Effects 146 packages; Text-animation composites ~40. |

**NOT in Build #12 scope:** Brand kit (trial-gated single card — out of scope,
§26 row 8); cloud avatar generation, licensed voices, licensed music/stock
(IMPOSSIBLE — never copy); Optical flow / AI movement (IMPOSSIBLE —
desktop-only / no frame interpolation); Overlay (UNSTUDIED — contents unknown,
§26 row 1); §24 D1 (DISPUTED — Part 7 leaves it open). Curve-tiles-apply and
mask shapes are verified already-wired (§27 code checks above) and need no work.

**Sources:** `CAPCUT-FIRSTHAND-ANALYSIS.md` Parts 1–7; `CAPTIONS-TAB-COVERAGE.md`
(Stream B3); `CAPCUT-EFFECTS-MAP.md` (Stream 9); `CAPCUT-FOOTAGE-COMBO-MAP.md`;
`EFFECTS-TRANSITIONS-PREP-MAP.md`; code verified by grep/read on 30 Nov 2026 at
HEAD `f1f183f3` + uncommitted Build #11 work (195 files changed, `git status`).
Part 7 report landed 30 Nov 2026 ~21:15 PKT. No code changed, nothing committed
or pushed for this audit.

---

## 28. Build #13 (Stream F) — transitions / effects / filters

**Scope:** §§8–10 only — the package-count stream. 103 new packages, all original
implementations, no CapCut asset/template/behaviour copied: 5 transitions, 62
filters, 36 effects (`src/crates/concat-effects/packages/concat.*/`). Package totals
went 220 → 323 (99 effect + 131 filter + 68 transition + 25 audio); the parity
test in `crates/concat-effects/src/catalogue.rs` pins 68 transitions and 323
packages. Every new package ships `effect.toml` + `effect.wgsl` + `fixtures.toml`
with default/min/max probes pinned analytically from the display-space library
(validated against the Build #12 fixtures first); the GPU probe suite in
`concat-render` is the check that confirms them on hardware.

**What moved:** §9 39 rows MISSING-PORTABLE → HAVE (34 Build #12, 5 Stream F);
§10 77 rows MISSING-PORTABLE → HAVE (13 Build #12, 64 Stream F) and HD Pet →
IMPOSSIBLE; §8 64 entries MISSING-PORTABLE → HAVE (23 Build #12, 41 Stream F).
Grand totals (§21): HAVE 382→562, MISSING-PORTABLE 547→366, IMPOSSIBLE 635→636.

**What is still missing, in these sections:** §9 Memory 2 (name-only, behaviour
unobserved — no look invented for it); §8's 82 portable rows (overlays / stickers /
frames, particles, segmentation / face / pose work, 3D pop-out, mesh and
motion-vector warps, graphic overlays unclear from the name alone — see §8's HAVE
paragraph and §23). §10 has no portable row left.

**Known gap carried forward:** the 103 new packages ship without bundled cards, so
they extend the already-failing `every_built_in_picture_package_ships_a_card` test
in `crates/concat/src/studio.rs` (run `scripts/bundle-cards.sh` to generate cards;
cards were not faked). New packages need no new i18n keys — names come from the
manifests — and no shared-file changes (no `lib.rs` / `app.slint` edits).
