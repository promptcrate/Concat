# Cupcat caption rebuild plan — from the CapCut firsthand study

Read-only audit, Build #13 (local HEAD `46f08a49`). No code was edited.
Source of truth: `CAPCUT-FIRSTHAND-ANALYSIS.md` (passes 1–9, 883 lines).
Audited: `src/crates/concat/src/panes/captions.rs` (8,463 lines),
`src/crates/concat/ui/dialogs/captions.slint`, `src/crates/concat/ui/inspector/text-panel.slint`,
`src/crates/concat/ui/workspace/media-pane.slint`, `src/crates/concat/src/presets.rs`,
`src/crates/concat-core/src/motion.rs`, `src/crates/concat-effects/packages/concat.caption-reveal/effect.wgsl`,
`src/crates/concat-speech/src/transcribe.rs`, `src/crates/concat-speech/src/apart.rs`,
`src/crates/concat-host/src/models.rs`, plus timeline/stage/inspector files cited below.
All paths below are relative to `~/workspace/concat/src`.

## 0. What this plan is — and what it is NOT

The user ordered: study CapCut's caption + preview system thoroughly, find what is
wrong in Cupcat, remove Cupcat's captions and rebuild them from the CapCut learning.
This plan does that for the **presentation, preview, selection and generate layers**.
It does NOT delete the working engine underneath: the 395-entry animation library,
the reveal shader, the one-animation-per-caption model, or the transcribe path —
those are verified working and are kept (see §5). "Remove and rebuild" applies to
the surfaces listed per stream in §4: the Styles grid component, the tile
components, the preview-playback logic, the list/canvas selection wiring, and the
missing Basic panel.

**Exact name/count parity with CapCut is NOT an achievable target and is NOT in
this plan.** CapCut's own tile names and counts vary by session — Captions tab
67 (Pass 3, signed-in) vs 27 (Pass 8, guest) vs 37 (Pass 9, guest); In ~110 vs
36 vs 31; Out ~70 vs 32+ vs 27; Loop ~89 vs 60+ vs 54 — and the names differ
almost entirely between sessions. **Behaviour parity is the target:** tile design,
sample text, click-seek-play, stop points, Apply-to-all defaults, global styles.
Do not chase CapCut's exact tile names or counts in any stream.

## 1. Verdict counts

- **MATCH: 10** — behaviour already equals CapCut (keep, do not touch; §5).
- **GAP: 13** — behaviour differs and is fixable (the rebuild; §2, §4).
- **IMPOSSIBLE: 6** — engine cannot do it; documented stand-ins only (§6).
- **Generate failure points: 11** — post-download points that can error on the
  user's Windows machine; no cause claimed, exact error line still unknown (§3).
- Already fixed, not a gap: the "Aa" preset fallback — all 660 `preset.toml`
  files parsed, 0 contain "Aa", 0 empty fallbacks (`presets.rs:544-567`).

## 2. Gap list (13)

### Styles + Apply-to-all (5)

| # | CapCut behaviour | Cupcat now (file:line) | Verdict | Rebuild step |
|---|---|---|---|---|
| S1 | Styles grid: 15 tiles, fixed 3-col, sample "Text" | Grid shows **617 tiles** (all 660 presets minus 43 `cc-tpl`); sample "Text" forced (`studio/keyframes.rs:2024-2035`) — sample MATCHES, count/layout do not. Columns auto-fill, not fixed 3 (`ui/workspace/media-pane.slint:1700-1720`). The "28 looks" exist only in a test comment (`presets.rs:678-690`); no code filters the grid to them | GAP | Filter Styles grid to the 28 caption looks, fixed 3-col grid |
| S2 | Style tiles are STILL images (no motion, no tooltip, no canvas change on hover) | `PresetCard` loops its entrance preview on a 33 ms timer (`ui/workspace/media-pane.slint:1144-1160`); click itself is seek/play-free (MATCH, `lib.rs:1857-1861`) | GAP | Make Styles-grid tiles still (stop the auto-playing preview loop on that grid) |
| S3 | Selected style tile gets a teal border | **No selected state at all in the grid.** `PresetCard` takes no `current` prop; `CaptionStyles.current` (`ui/dialogs/captions.slint:31`) is never wired into the grid. Border is hover-only indigo `#6366f1` (`media-pane.slint:1180-1183`) | GAP | Pass `current` into `PresetGrid`/`PresetCard`, draw a teal border on the selected tile |
| S4 | Presets has a Templates sub-tab; black tiles, pangram "THE QUICK BROWN FOX", first tile None; tiles unnamed | Exists as a **second grid stacked below Styles on the same Templates tab**, not a sub-tab (`media-pane.slint:2096-2130`); 43 `cc-tpl` presets, sample forced to "THE QUICK BROWN FOX" (`keyframes.rs:2039-2044`) — sample MATCHES; but no None tile, preset names printed under tiles (`media-pane.slint:1225-1233`) | GAP | Split into real Styles/Templates sub-tabs, add a None tile, hide tile names |
| S5 | Caption Basic panel exists with "Apply to all" CHECKED by default; plain-heading Basic has it UNCHECKED | **No caption Basic panel exists at all** — "Basic" appears nowhere in `captions.slint` or `media-pane.slint`. Plain-text `TextPanel` (`ui/inspector/text-panel.slint`) has no Apply-to-all checkbox; caption edits via `clip_set` → `style_targets()` (`studio/placing.rs:741-761`) are implicitly lane-wide for captions, with no toggle | GAP | Add a caption Basic panel (Fill/Stroke/Background/Shadow/Glow, font, size, opacity, transform, position; Apply-to-all CHECKED by default) + plain-text Basic Apply-to-all UNCHECKED by default (or at minimum expose the lane-wide behaviour behind an explicit checkbox) |

### Animation tiles + preview (4)

| # | CapCut behaviour | Cupcat now (file:line) | Verdict | Rebuild step |
|---|---|---|---|---|
| A1 | Captions-tab tiles: small black squares, sample "ABC123"; 37 tiles (Pass 9) | **42 distinct Captions-tab rows + None (43 shown)**, from 395 library entries (`panes/captions.rs:8004-8025`, test `:8216-8224`). Rows show the **caption's own opening words** (≤14 chars, `preview_words`, `captions.rs:260-299`); "ABC123" only the no-caption fallback (`:247-249`). Format is 36 px list rows with a 58 px continuously auto-playing mini-preview (`ui/dialogs/captions.slint:182-189,307`), not black square tiles | GAP (by design — decision needed) | Tile face shows "ABC123" like CapCut (the user explicitly demanded CapCut's preview words); the row keeps the effect name; the in-canvas preview keeps playing the real caption words. Do NOT chase the 37 count |
| A2 | In 31 / Out 27 / Loop 54 distinct (Pass 9; varies per session) | In **25** / Out **23** / Loop **22** distinct (+ None each); `Move::ALL` 27 (`concat-core/src/motion.rs:82`), `Cycle::ALL` 22 (`:359`). Loop is far behind; In/Out close | GAP | Add distinct Loop behaviours (new Cycle primitives) if Loop parity matters; add In/Out where cheap. Behaviours only — do NOT chase CapCut's names |
| A3 | Tile click: selects (teal border) + seeks to near caption start + auto-plays; stop points In +0.5 s after start, Out at caption end with caption gone, Loop 0.5 s before end, Captions through to end; clicking another tile mid-preview replaces + restarts; click at caption end did not seek/play | Seek + auto-play + replace/restart MATCH (`preview_caption_animation`, `studio/inspector.rs:879-890`; `preview_from`, `studio/monitor.rs:319-327`; None clears without playback, `inspector.rs:868-872`). **No auto-stop exists anywhere** (no `pause_at`/`preview_stop`/`stop_at` in code); playback runs to timeline end. Seek target is the **first caption on any lane** (earliest start), not the selected caption. No caption-end exception | GAP | Add per-tab auto-pause (In start+0.5 s, Out at end, Loop end−0.5 s, Captions at end); seek to the **selected** caption's start |
| A4 | "Loop duration" control on Loop tab ONLY ("In and out motion duration" on all tabs) | Both duration Params exist with 0.5 s defaults (`ui/workspace/media-pane.slint:2280-2310`; Slint defaults `captions.slint:97-98`); set-before-tile resets, set-after sticks (`inspector.rs:833-836`, `897-925`) — MATCH. **But the footer is shared across all four sub-tabs with no `anim-slot` gate** (`media-pane.slint:2270-2310`), so Loop duration shows on In/Out/Captions too | GAP | Gate the Loop-duration Param to the Loop tab only |

### Caption list + canvas (4)

| # | CapCut behaviour | Cupcat now (file:line) | Verdict | Rebuild step |
|---|---|---|---|---|
| L1 | Left caption list highlights the caption under the playhead in teal | `CaptionList.selected-id` is published purely from the selection (`studio/keyframes.rs:2053`); no playhead input; row paints `Theme.accent-soft` when `entry.id == selected-id` (`ui/dialogs/captions.slint:490`). Default accent is ember `#ff6b35` (`ui/theme/dark.slint:155`) | GAP | Publish a separate playhead-caption id; highlight that row in teal, distinctly from the selection row |
| L2 | Clicking a list entry seeks (observed 00:04:04 → 00:02:00; why not caption start is UNRESOLVED), highlights teal, selects timeline clip, shows on canvas | Split across two controls: row click → `ListSelected` only sets `studio.selection` with **no seek** (`panes/captions.rs:534-538`, wired `captions.slint:496`); the ▶ button → `ListPlayed` selects, seeks to the **exact caption start**, auto-plays if paused (`captions.rs:539-556`, wired `captions.slint:507`). Row-click alone does not guarantee canvas visibility (preview follows playhead; overlay drawn only for clips under playhead, `studio/stage.rs:167-172`) | GAP | Make row click seek to the exact caption start (as `ListPlayed` already does — do NOT copy CapCut's unexplained 00:02:00 offset), so selection + seek + canvas display happen in one click |
| L3 | Clicking caption text on canvas does NOT seek; selects caption (teal box, handles, rotate handle, duplicate/… toolbar) + puts a text caret in the words | No-seek MATCH (`stage_pressed`, `studio/stage.rs:261-310`, no playhead write); handles MATCH (1.5 px accent outline, 4 corner + 4 edge grips, round rotate handle on 22 px stem, `ui/workspace/preview-pane.slint:296-460`). **No floating duplicate/… toolbar exists** (Duplicate is menu-only, `studio/menus.rs:798`); **no `TextInput`/caret on canvas at all** (double-click only fits viewport, `preview-pane.slint:1020`); stage press flushes/commits out of a title's text field (`stage.rs:273-277`) | GAP | Add a floating duplicate/… toolbar for a selected canvas caption, and in-canvas text editing with a caret |
| L4 | At the exact boundary (00:03:00) the canvas shows the FIRST caption's final/out state, not the second caption's first frame | Inclusion is half-open `[start, end)` (`stage.rs:160-161`, corroborated by `covers()` in `concat-export/src/resolve.rs:194,224`); adjacent cues clamped so the boundary is exact (`concat-doc/src/commands/project.rs:379`). At t = end of caption 1, caption 2 is under the playhead — the opposite of CapCut | GAP | Special-case the exact boundary instant to hold the outgoing caption's final frame instead of switching to the incoming caption's first frame. Scope to preview only, NOT export timing |

## 3. Generate-error failure points (11) — the user's main complaint

Verified before this audit (do not re-verify): the Build #13 path is wired
end-to-end (Generate → auto-download Tiny → `DownloadFinished` → re-run
transcribe); download sources fall through (GitHub mirror 404 → Hugging Face
pinned commit → hf-mirror); the upstream `ggml-tiny.bin` was actually
downloaded and its size (77,691,713) + SHA-256 match the table exactly. The
failure is on the user's Windows machine at an unknown step — **the exact error
line is still unknown and is the single most useful diagnostic.** Errors reach
the user via the `Finished` handler (`panes/captions.rs:399`, panel message at
`:472`, or a toast if the panel was closed). Logs live in
`%LOCALAPPDATA%\app.concat.editor\logs` (`concat-host/src/logs.rs:25-27`).
Model dir on Windows: `%LOCALAPPDATA%\app.concat.editor\whisper-models\ggml-tiny.bin`
(`concat-host/src/dirs.rs:60-70`; a `portable` folder beside the exe redirects
everything there instead).

| # | Failure point (file:line) | What the user would see | Diagnostic needed |
|---|---|---|---|
| G1 | Pre-existing model file is **never verified** — `download_model` returns `Ok` if the file merely exists (`concat-speech/src/transcribe.rs:1016-1027`); `status` `downloaded` is just `.is_file()` (`:992-1004`); `run` checks `is_file()` again (`:1116-1121`). A file placed by hand, left by an older build, truncated by antivirus/disk error, or corrupted after download bypasses every check; Settings still shows Tiny as installed | `"could not load the model: {error}"` (`transcribe.rs:1193-1194`), or a native crash (G10) | File's exact size (must be **77,691,713**) and SHA-256 (must be `be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21`). Fix to test: delete `ggml-tiny.bin` and Generate again so it re-downloads + SHA-verifies |
| G2 | Whisper CPU kernels (`ggml-cpu-*` DLLs) missing/unloadable beside the exe (`transcribe.rs:284`, error `:342-345`: `"whisper's CPU kernels (ggml-cpu-*) are missing from {exe-dir} - reinstall Cupcat"`; called in `run()` at `:1132` and `:1190`). Windows shared build `GGML_BACKEND_DL=ON` (`.github/workflows/build-app.yml:214`); staging copies `whisper.dll`, `ggml*.dll` beside `cupcat.exe` (`:992-1000`). Triggers: user copied only `cupcat.exe` out of its folder; antivirus quarantined a DLL; install path has non-UTF-8 characters (folder silently skipped, `folder.to_str()` at `~:330`); CPU older than any shipped module. Result cached per process (`OnceLock`) — retrying without restarting cannot help | That exact string in the panel | Run `cupcat.exe --whisper-cpu` from a terminal (`src/main.rs:66-70` prints `whisper runs on {cpu}` or the error); list the exe folder for `whisper.dll`, `ggml.dll`, `ggml-base.dll`, `ggml-cpu-*.dll` |
| G3 | A previous transcription/download still holds the single-flight slot (`transcribe.rs:1105-1115` → `gate.begin`; `concat-host/src/jobs.rs:83-92`: `"a {what} is already running - wait for it or cancel it first"`; same shape for the download gate, `transcribe.rs:1022`). Also `"transcriber state poisoned"` (`transcribe.rs:1183`) if the model mutex was poisoned by a panicking run | That exact string; a second Generate instantly "fails" and looks like Generate is broken | Whether a previous run was still showing progress / had been cancelled; restarting the app clears it |
| G4 | Model file vanished between download and run, or the app looks in a different data dir (`transcribe.rs:1116-1121`: `"model {id} is not downloaded - see Settings > Transcriber"`). AV deleted it after download; **portable vs installed mismatch** — download went to `%LOCALAPPDATA%` but a `portable` folder beside the exe now redirects `AppDirs` (or vice versa) | That exact string — note it says "not downloaded" even though a download just succeeded, a strong pointer to this point | Does `%LOCALAPPDATA%\app.concat.editor\whisper-models\ggml-tiny.bin` exist right now, and is there a `portable` folder beside `cupcat.exe`? |
| G5 | Panel guards — Generate silently does nothing: no subject clip → `"The clip is no longer on the timeline"` (`locales/en.json:28`); clip has no media → `"This clip has no file to transcribe"` (`:27`); only clips passing `clip_has_sound` are offered (`panes/captions.rs:1360-1364`, `studio/menus.rs:1109-1114`, `doc_view.rs:215-217` — `has_sound` is set at import/probe time, `concat-import/src/media.rs:122,150-152`, not a live check). Also `"nothing to transcribe: the clip covers no time"` (`transcribe.rs:1125`) if the window is ≤ 0/NaN | One of those short panel messages, or apparently nothing | Exact panel text; whether a sounding clip is actually selected/on the timeline when Generate is pressed (opening Generate with an image clip or nothing selected runs nothing) |
| G6 | Audio cannot be decoded from the clip — FFmpeg path (`transcribe.rs:1136-1152`: `AudioDecoder::open(…16 kHz mono F32…)` then `collect_f32()`; `concat-media/src/samples.rs:305-340` `PlainDecoder::open`: `"open failed for {path}: {detail}"` (`error.rs:18-25`); no audio stream → `"{path} has no audio stream"` (`error.rs:81-86`); seek past end → `"seek failed for …"`). The `has_sound` flag (G5) can be true for a video whose audio is actually absent/undecodable — this is where that lie is caught | The FFmpeg-flavoured string above, naming the file | Exact panel text + whether the clip plays sound in the app's own preview; try a different clip/file |
| G7 | Clip has an audio stream but no audible speech — silent success, looks like failure. Empty samples → `"nothing to transcribe: the clip has no audio"` (`transcribe.rs:1152`); VAD reel empty → `Ok(vec![])` → toast `"Nothing was said in that clip"` (`locales/en.json:51`), no error, no captions. Can also happen with speech present: sound under the −55 dBFS `QUIET` threshold, or whisper pruning dropped every line (`keep_segment`/`made_up`, `~:1300-1360`); log line `"transcribe: no speech heard in {total:.1} s of sound"` | The toast text (vs a real error) | Toast text; whether the clip is music-only, silent, very quiet, or its audio is audible in preview |
| G8 | VAD model write failure — silent degradation, not an error (`transcribe.rs:804-815` writes bundled Silero model into the models dir via `part-{pid}` + rename; on failure `speech_spans` returns `None`, `transcribe.rs:476`, whisper hears the whole sound instead, only a `log::warn!`). A read-only/locked models dir cannot by itself produce a panel error here | No panel error; timings may be off | Writable-location data point only (same dir as G1/G4) |
| G9 | Whisper model load / language detect / run errors. Load: `"could not load the model: {error}"` (`:1193-1194`); `"could not start transcribing: {error}"` (`:1203-1204`). Language: `"captions do not support the language {code:?}"` (`:1127`, `:1478ff`); `"could not hear the language: {error}"` (`:1502-1525`, multilingual + auto-detect only). Run: `"transcription failed: {error}"` (`:1299-1308`, e.g. whisper `"failed to encode"`). `whisper_gpu()` on non-macOS always returns `Err("this build has no GPU path")` — GPU failure is NOT a Windows failure mode, it just runs on CPU | One of those exact strings | The exact string |
| G10 | Worker subprocess dies — the most Windows-specific path. Default: spawn `current_exe --worker transcribe` (`panes/captions.rs:1107-1114`, `concat-speech/src/apart.rs:96-128`); `Policy::once()` (`concat-worker/src/lib.rs:407-412`) = exactly one try, no retry. Spawn failure → `apart::transcribe` returns `None` → **silent fallback** to in-process transcribe (`captions.rs:1113`); invisible unless the in-process run then fails. Worker death (native whisper crash, AV killing the child, OOM): `"The transcribe stopped before it finished: the process doing it closed unexpectedly. Cupcat's log says why."` (`lib.rs:542-560`), remapped in `apart.rs:120-126` to `"The transcription stopped unexpectedly. A smaller model may get through: …"`. In-process fallback (`CONCAT_TRANSCRIBE_IN_PROCESS` set, or `current_exe()` failed): the same native crash **kills the whole editor** instead — user sees the app vanish with no panel message. Slow-machine variant: worker declared hung after 15 min without progress (`apart.rs:91-93`) | The `"stopped …"` panel text, or the app vanishing entirely | The `"stopped …"` panel text; the log's `FATAL […] crash: 0x… in <module>.dll+0x…` line (names the faulting DLL — `ggml-cpu-*.dll` points at G2, `avcodec-*.dll` at G6); whether the editor itself closed vs only the run failed; whether `CONCAT_TRANSCRIBE_IN_PROCESS` is set |
| G11 | Writable locations (Windows): model dir `%LOCALAPPDATA%\app.concat.editor\whisper-models` (`transcribe.rs:251-255`) → `"could not create {dir}: {error}"`; VAD model same dir (silent fallback, G8); logs `%LOCALAPPDATA%\app.concat.editor\logs` (log loss only); settings/prefs `%APPDATA%\app.concat.editor` (`dirs.rs:60-70`); portable mode `portable\` beside the exe redirects all of the above. No temp-dir writes exist on the transcribe path (worker uses stdin/stdout pipes) | As listed | Whether the model dir is writable; whether a `portable` folder exists beside the exe |

What the audit rules out: a SHA mismatch or network failure is **download-phase**
(`models.rs:625-640` verify; `fetch` deletes the partial and reports `"could not
download ggml-tiny.bin from …"`) — not a post-download generate failure,
**except** via G1 (a pre-existing file bypasses verification entirely). Not
checked: whether Build #13's shipped zip actually contains the DLLs from G2
(needs the artefact, not the repo); the user's exact panel text, log lines,
file size/SHA, and CPU model are still unknown — those four items would
discriminate between G1, G2, G6, G7 and G10.

## 4. Rebuild plan — streams for parallel workers

### Stream A — Styles grid rebuild (S1, S2, S3, S4)
- **Remove:** the unfiltered 617-tile Styles grid; the auto-playing `PresetCard`
  preview loop on the Styles grid; the stacked Templates grid below Styles.
- **Build:** Styles grid filtered to the 28 caption looks, fixed 3-col grid,
  sample "Text", STILL tiles (no timer, no hover motion); selected tile gets a
  teal border (wire `CaptionStyles.current` into `PresetGrid`/`PresetCard`);
  real Styles/Templates sub-tabs; Templates grid with a None tile first,
  "THE QUICK BROWN FOX" samples, no names under tiles.
- **Files:** `ui/workspace/media-pane.slint` (~1121-1233, 1700-1720, 2096-2130),
  `ui/dialogs/captions.slint` (~20-33), `src/studio/keyframes.rs` (~2024-2044),
  `src/presets.rs` (~678-690, promote the 28-look set from test comment to code).

### Stream B — Animation tiles + preview playback (A1, A3, A4)
- **Remove:** the continuously auto-playing 58 px row mini-preview; the shared
  footer with no tab gating; the seek-to-first-caption behaviour.
- **Build:** tile face shows "ABC123" like CapCut (row keeps the effect name;
  in-canvas preview keeps playing the real caption words); per-tab auto-pause
  (In start+0.5 s, Out at caption end with caption gone, Loop end−0.5 s,
  Captions at caption end); seek to the **selected** caption's start on tile
  click (keep: replace + restart on re-click; None clears without playback);
  gate the Loop-duration Param to the Loop tab only.
- **Files:** `ui/dialogs/captions.slint` (~182-189, 195, 292-310),
  `ui/workspace/media-pane.slint` (~2270-2345), `src/studio/inspector.rs`
  (~810-890, 897-925), `src/studio/monitor.rs` (~319-327),
  `src/panes/captions.rs` (`preview_words` ~247-299, `captions_entries` ~8004-8025).
- **Decision recorded:** "ABC123" on the tile face per the user's explicit
  demand ("jo words CapCut ky preview mn hoty hn waisy ismn bhi hn"); do NOT
  chase the 37 count.

### Stream C — Caption list + canvas selection (L1, L2, L3, L4)
- **Remove:** selection-only list highlight; row-click-without-seek; the
  half-open boundary switch in preview.
- **Build:** separate playhead-caption id published to the list; that row
  highlighted teal, distinctly from the selection row; list row click seeks to
  the exact caption start (selection + seek + canvas display in one click);
  floating duplicate/… toolbar for a selected canvas caption; in-canvas text
  editing with a caret; boundary instant holds the outgoing caption's final
  frame (preview only, never export timing).
- **Files:** `src/studio/keyframes.rs` (~2053), `ui/dialogs/captions.slint`
  (~490, 496, 507), `src/panes/captions.rs` (~534-556), `src/studio/stage.rs`
  (~160-172, 261-310), `ui/workspace/preview-pane.slint` (~296-460, 1020),
  `src/studio/menus.rs` (~798).

### Stream D — Caption Basic panel (S5)
- **Remove:** the implicitly lane-wide caption editing with no toggle
  (`style_targets()`, `src/studio/placing.rs:741-761`).
- **Build:** a caption Basic panel — font, size, Fill/Stroke/Background/Shadow/
  Glow, opacity, transform, position — with Apply-to-all CHECKED by default;
  a plain-text Basic Apply-to-all UNCHECKED by default (or at minimum expose
  the existing lane-wide behaviour behind an explicit checkbox).
- **Files:** new panel in `ui/dialogs/captions.slint` (or the Captions right
  rail), `ui/inspector/text-panel.slint`, `src/studio/placing.rs` (~741-761),
  `src/panes/captions.rs` (Basic application logic).

### Stream E — Loop library growth (A2)
- **Remove:** nothing (additive stream).
- **Build:** new `Cycle` primitives in `concat-core/src/motion.rs` (`Cycle::ALL`
  22 → more) and new `Move` entries where cheap, so the Loop tab grows toward
  CapCut's 54 distinct behaviours and In/Out close their small gaps — distinct
  behaviours only, each a real transform with tests, each landing as a library
  row. No name-chasing: rows are named for what the behaviour visibly does.
- **Files:** `concat-core/src/motion.rs` (~82, ~359), `src/panes/captions.rs`
  (library entries ~1455+, test `:8216-8224` counts must be recomputed),
  `scripts/locales.py` (new `motion.*` keys to all locales, as in Build #13).

### Stream F — Generate reliability + diagnostics (G1–G11)
- **Remove:** the blind `is_file()` trust in `download_model`/`status`/`run`;
  the silent worker-spawn fallback (make it visible in the log at least).
- **Build:** verify an existing model file (size + SHA-256) before transcribing;
  on mismatch, delete it and re-download with verification; surface the exact
  error string plus the log path (`%LOCALAPPDATA%\app.concat.editor\logs`) in
  the panel message for G2/G9/G10 failures; check `ggml-cpu-*.dll` presence at
  Generate time and report the exact missing-DLL message before starting;
  detect the portable-vs-installed data-dir mismatch and say so in the
  message; keep the existing G5/G7 messages (they already distinguish
  no-clip / no-sound / no-speech). Add a Settings "Verify model" action that
  reports size + SHA vs the table. **This stream cannot fix the user's
  machine by itself** — the four discriminating items (exact panel text, log
  lines, model file size/SHA, CPU model) are still needed from the user.
- **Files:** `concat-speech/src/transcribe.rs` (~284, 342-345, 992-1027,
  1105-1152, 1190-1204), `concat-speech/src/apart.rs` (~91-128),
  `concat-worker/src/lib.rs` (~407-412, 542-560), `src/panes/captions.rs`
  (~399, 472, 488, 1018-1052), `concat-host/src/dirs.rs` (~60-70),
  `concat-host/src/logs.rs` (~25-27).

## 5. KEEP — verified matches, do not touch

- Style click applies instantly with no seek/play (`lib.rs:1857-1861`).
- Animation Apply-to-all: one shared checkbox, UNCHECKED by default
  (`captions.slint:99-106`); ticked = all lanes, unticked = first lane
  (`inspector.rs:702-710`) — optionally also gate `set_caption_reveal`
  (`inspector.rs:790-800`) on the checkbox for consistency.
- Styles are GLOBAL, no styles Apply-to-all checkbox
  (`captions.rs:8062-8093`).
- Duration controls: 0.5 s defaults, set-before-tile resets, set-after sticks
  (`media-pane.slint:2280-2310`, `inspector.rs:833-836, 897-925`).
- Captions tab has no duration control of its own.
- One animation per caption; four tabs are browse lists over the same library
  (`look.rs:200-250`, `inspector.rs:797-798, 810-871`).
- Timeline clip outline stays on the last-clicked clip only
  (`ui/timeline/lanes.slint:615-616`).
- Canvas caption click does NOT seek and shows selection handles
  (`studio/stage.rs:261-310`, `preview-pane.slint:296-460`).
- Dedicated caption (CC) track above video, orange `#f07d1a`; selecting a
  caption jumps the library to the Captions Animations tab
  (`commands/project.rs:364-368`, `panes/captions.rs:187-190`,
  `studio/placing.rs:775-790`).
- The 395-entry animation library and its counts test (`captions.rs:8217`).
- The transcribe/download wiring itself (Generate → auto-download Tiny →
  `DownloadFinished` → re-run transcribe; sources fall through GitHub 404 →
  HF pinned commit → hf-mirror).

## 6. IMPOSSIBLE — documented stand-ins, not rebuild targets

Verified in code; do not propose as fixable in any stream:

1. **Per-word accent colour in the render.** The reveal shader has no colour
   channel: `Params` has no colour field, active word only brightened
   `c.rgb * 1.3`, spoken words dimmed to `alpha * 0.45`
   (`concat.caption-reveal/effect.wgsl:1,153,158`). The tile preview shows
   the real yellow/green/black (`highlight_color`, `captions.rs:7940-7955`,
   only 10 named entries mapped) — preview-only, stated honestly in
   `captions.slint:292-310`. True re-colour needs per-word runs in the
   renderer, not a shader tweak. This covers Karaoke 3's yellow-on-purple /
   black-on-yellow cumulative re-colour, Word By Word's dim-grey next word,
   and Highlighting's black-on-white plate.
2. **Per-word giant-word zoom / per-word shake.** The shader: "a scale or
   rotation entrance has no per-word form here — the baked picture carries no
   word rectangles" (`effect.wgsl:120-135`). One-at-a-time *visibility* exists
   via the reveal gate; per-word scale does not. Closest rebuild: a
   `reveal:true` Shake row (words arrive one at a time under whole-line Jitter).
3. **Blur** (Glow's smear→sharp, Blur Wipe/Blur Scrolling) — no blur in this engine.
4. **Particles / scatter / dissolve, true 3D, audio-reactive, RGB split / prism.**
5. **Per-word font / frame / size** — Multi Fonts, Word Frame, Hierarchy
   (per-word size), Underscore (underline animation).
6. **Per-phrase-only visibility** (Phrase Zoom In 2 shows cumulative; Travel
   dims earlier phrases to 0.45 at best), font-swap loops, cursor-block
   effects, shadow-as-the-effect, 3D relief / scanlines / ghosting.

## 7. Verification (per stream, before any push)

- `cargo fmt --check` clean on touched crates; `cargo test` for
  `concat-doc`, `concat-core`, `concat-effects` (and the `captions` subset of
  `concat-host`) on this VM — 0 failures.
- `cargo check -p concat` OOMs on this VM as before; **CI is the typecheck**
  for `concat`-crate Rust and Slint edits.
- Recompute the library-counts test (`captions.rs:8216-8224`) after Stream E.
- `scripts/locales.py --check` exits 0 after any new i18n keys.
- GUI behaviour (tile clicks, stop points, list seek, boundary hold, Basic
  panel) cannot be run on this VM — verify by walking the built exe on
  Windows along the exact path the user will take, as with Builds #11–#13.
- Generate diagnostics (Stream F): verify the new messages appear for each
  simulated failure (missing DLLs, corrupt model file, no-sound clip) before
  claiming the generate issue fixed — and still collect the user's exact
  error line, which is the one diagnostic no code change can replace.

## 8. Open items the audit could not close

- The user's exact Generate error line (Build #13, his machine) — needed to
  discriminate G1 / G2 / G6 / G7 / G10. Asked twice; still outstanding.
- Whether Build #13's shipped zip actually contains the `ggml-cpu-*.dll` set
  from G2 (needs the artefact, not the repo).
- CapCut's "Apply to all" multi-caption animation batch-apply (untested in
  the study — only one caption remained); Cupcat's lane-scope nuance (§2, S5
  note) stands as the closest behaviour.
- CapCut's unresolved list-click seek offset (00:04:04 → 00:02:00, not caption
  start) — do NOT copy; Cupcat seeks to the exact start (L2).
- Whether earlier Captions animations stay active after applying an In/Loop
  (Pass 9.5 unresolved) — do NOT claim mutual exclusivity beyond the
  single-animation model already verified.
