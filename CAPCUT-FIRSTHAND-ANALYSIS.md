# CapCut caption system — firsthand analysis (30 Nov 2026)

Source: live CapCut **web editor** (capcut.com/editor) used as a guest, 30 Nov 2026,
10:59–11:17 UTC. No sign-in, nothing posted/published/exported/paid.
Full browser report: see the handoff record for browser-task
8b5db1f9-f622-59c1-b451-fad6db72d574.

## 0. Access — what was reachable without an account

- capcut.com/editor loads the full editor as a **guest** ("Try guest mode").
  Banner: projects are not saved permanently unless signed in.
- **Blocked by sign-in:** media upload, auto-captions Generate, /my-edit dashboard.
- CapCut has **no Linux desktop app**; the Windows installer download is
  JS-gated — direct curl probes of capcut.com/download variants returned
  500/502, no direct .exe link in the static page. The web editor IS the
  real CapCut and is what was explored firsthand.
- Left rail: Media, Templates, Elements, Audio, Text, Captions, Transcript,
  Effects, Transitions, Filters, Brand kit.
- Test clip: built-in stock "interview" clip, 20.06 s, vertical 9:16.

## 1. Auto captions

- Captions panel → "Generate captions" tab. Three method cards:
  **Auto captions** (diamond), **Manual captions**, **Upload caption file**
  (.srt, .ass, .lrc).
- Auto card expands to: "Language used in video" (default English US) +
  purple **Generate** button with a **Pro** pill. Same settings in a popover
  from the CC icon, plus "☐ Clear current captions".
- **23 languages** in the dropdown: Arabic (SA), Bengali (BD), Burmese (MM),
  Chinese simplified (CN), Dutch (NL), English UK (GB), English US (US),
  Filipino (PH), French (FR), German (DE), Indonesian (ID), Italian (IT),
  Japanese (JP), Korean (KR), Malay (MY), Polish (PL), Portuguese (BR),
  Romanian (RO), Russian (RU), Spanish (MX), Thai (TH), Turkish (TR),
  Vietnamese (VN). Search box on top.
- No bilingual option in the auto-caption popover.
- Clicking Generate reopened the sign-in modal → **auto captions could not
  be run; transcription result, caption track/blocks, word-level timing and
  per-word behaviour are UNVERIFIED firsthand.** Marketing page
  (capcut.com/tools/ai-caption-generator) claims ASR, high accuracy on fast/
  casual speech, 20+ languages, customisable templates, SRT import; its FAQ
  says the AI caption feature is free — but in the editor Generate is
  badged Pro. Claims, not verified.

## 2. Caption styles — Presets (Styles + Templates) and Basic

- Selecting a caption opens a right-side property rail with five tabs:
  **Presets, Basic, Text to speech, AI avatars, Animation**.
- Caption sits at the bottom of the video frame; default small white text.
- **Presets → Styles:** grid of tiles, first tile ⊘ (no style, selected).
  Tiles are **unnamed** — each shows the word "Text" in that style only.
  Seen: white on black rounded rectangle; black on white; orange–yellow
  gradient on light grey; black with yellow highlight on light grey; blue on
  light blue-grey; more colour/font variants on scroll. No category headings,
  no names. Style tiles do NOT animate. No Pro badges seen on Styles tiles.
- **Presets → Templates** (red dot = new): grid whose previews use the
  pangram **"THE QUICK BROWN FOX"**. First tile None. Examples: yellow italic
  "BROWN FOX" on black; white "THE QUICK" on black; mostly black-background
  variants with coloured sample text. Also unnamed. Applying one changed the
  caption to white text on a black strip and changed the font.
- **Basic tab:** font search + font combobox ("Default"; became "DouyinSans"
  after the black template) + size combobox (default 10). Font dropdown:
  **260+ fonts** under "CapCut preset", many scripts (Arabic, Latin, Japanese,
  Thai, Korean, Chinese) with a **"Commercial use"** switch (off).
  Style section with sub-tabs **Fill, Stroke, Background, Shadow, Glow**
  (Glow off). Fill: colour picker, Recents row (eyedropper + custom rainbow)
  and **21 Recommended swatches (3 rows of 7)**. Then **Opacity** 100%,
  **Transform — Scale** 100%, **Position X 0 / Y -672**, **Rotate 0°**, footer
  **"☑ Apply to all" (checked by default in Basic)**. Fill recolours the
  whole line; **no separate highlight colour for the active word exists.**

## 3. Caption animations — In, Out, Loop, Captions (~250 named entries)

- Animation tab has four sub-tabs: **In, Out, Loop, Captions**. Each opens
  with a **None** tile (⊘). Every entry is a tile with an **animated preview
  thumbnail** (thumbnails visibly animate/loop in the grid).
- Sticky **"☐ Apply to all"** checkbox at the bottom of the Animation popup
  (**unchecked** there, unlike Basic).
- **No duration control anywhere** — no slider/field; animation length is
  tied to the caption clip itself.
- **In — ~78:** Zoom In, Slide Right, Type 1, Type 3, Slide Up, Spin In 1,
  Wipe Right, Karaoke, Wipe Up, Wipe Left, Spin In 2, Flip and jump, Faulty
  text, Dissolve, Bounce In, Spring, Blur Wipe Left, Ribbon Unroll, Wave in,
  Dissolve Down, Concentrate, Glitch, Jolt Forward, Glitch Merge, Flutter,
  Channel Shift, Blue Text Jolt, Pixel Gather, Flip Verbatim, Color Glitch,
  Slat Close, Star Build, Glitch Assemble, Glitch Jitter, Shards Form,
  Sector Restore, Fault Flip, Pop Up, Comb Restore, Glitch Lock, Rgb Settle,
  Elastic Telescopic II, Pixel Light Up, Blur to the right, Sparkle Trail,
  Gold Wings, Rust Dust Wipe, Flipping, Crystal Build, Gold Spark Wipe,
  Laurel Glow, Shards Assemble, Glitter Gather, Glint Sweep, Spark Bar Rise,
  Orange Sparks, Prism Assemble, Crystal Sweep, Bouncing Letters,
  Star Converge, Throw Out, Gift Light Rise, Golden Particle, Golden Spark
  In, Blue Glint Wipe, Flower Glow, Spark Gather, Glitter Sweep, Star
  Stream, Magnetic Blocks, Ice Spark, Gold Star Trail, Star Trail,
  Crystal Wipe, Ember Sweep, Shard Assemble. (Sparkle Trail appears twice.)
- **Out — ~47:** Slide Right, Slide Left, Spin Out 1, Sunset, Vrille,
  Slingshot, Faulty text, Dissolve, Blow Away, Bounce Out, Spring,
  Blur Erase Left, Blur Erase Right, Wave out, Roll Out, Ice Rain Fade,
  Golden Dissolve, Fly Out, Icy Scatter, Icy Spark Fade, Ice Scatter,
  Dissolve Up, Dilute, Glitch, Flutter, Float Up, Green Backspace,
  Blue Backspace, Flip Verbatim, Neon Collapse, Ink Print, Random
  Typewriter, Pop Down, Elastic Telescopic II, Rotate Out, Abstract Spin,
  Gold Shell-Out, Trail, Flip Shrink-O, Throw Back, Hyperzoom, Slide Down,
  Jump Back, Ink Blurred, Echo Fade-Out, Fade In (listed under Out),
  Upside Down.
- **Loop — ~89:** Pulse, Wave, Wobble, Neon Flicker, Tremble, Color Glitch,
  Dance, Super Wavy, Random Flash, Data Distortion, Green Static, Pink Text
  Wave, Jiggle, Wavy Glow, Rose Jitter, Signal Glitch, Jiggly, Raster
  Flicker, Random Bounce, Wobble 2, Rotate, Wave 2, Super Wavy 2, Donut,
  Wobbly Projector 1, Wobble 3, Wave 3, Pixel Bounce, Terminal Cursor,
  Blue Scan Glow, Ink Print, Dual Flame Glow, Welding Glow, Blue Flame Glow,
  Red Liquid Glow, Aqua Glitch, Prism Bounce, Pink Blue Shake, Red Ember
  Glow, Amber Glitch, Red Glow Sweep, Gold Glint Pass, Prism Glitch,
  Blue Ghosting, Static Jitter, Teal Warp, Shout Out, Neon Text Warp,
  Gold Shine Pass, Current Fault, Pixel Jitter, Color Scanlines,
  Electric Jitter, Silver Glow, Satin Glow, Arc Flicker, Shake,
  Burning Outline, Iridescent Glow, Cyan Flicker, Pink Text Rift,
  Pink Torn Text, Fire Flicker, Flame Streak, Blue Distortion,
  Space Flip III, Float, Double Outline, Scrolling, Font Cycle, Font Shock,
  Text Jump Loop, Jubilant Loop, Offset Float, Throw Down, Audio Wave,
  Font Beats, Jitter, 3D Text Flip, Seaweed Dance, Oblique Glide,
  Warped Beats, Flip Neon, Jump Pieces, Blocks, Converge, Space Type,
  Retro Jumps, VHS.
- **Captions — ~42** (caption-specific, mostly word-level): Rotational Color
  Cast, Iridescence, Ripple, Flip Discoloration, Messy Stack, Waveform
  Sweep, Yellow Shell, Red Stack, Text Cluster, Beats, Big Firm,
  Random Combo (×2), Clockwise, Main Subject, Interlace Slide, Side Insert,
  Flip, Layered Fade, 2 Plus 1, Cross Combo, Graded Swap, Highlight Slide,
  Random Paste, Combo Paste, Quick Erase, Bracket Typing, Feather, Expand,
  Line-by-line Discoloration, Karaoke Pop, Green Text, End Color Change,
  Color Change & Zoom, Word Shrinking, Twist, Multiline Combo II,
  Border pop-up Ⅱ, Border pop-up Ⅲ, Background Fade, Slight Stretch,
  Spin and bounce, Zoom in & Color up.

## 4. Karaoke / word highlight

- Karaoke family: **"Karaoke"** (In tab); **"Karaoke Pop",
  "Line-by-line Discoloration", "Highlight Slide", "Word Shrinking"**
  (Captions tab). Karaoke Pop applied with no paywall (small shield badge —
  the only badge seen on an animation tile).
- Playing the video after applying Karaoke Pop: at the small preview size
  the whole line displayed in the applied blue style; **no per-word popping
  or highlighting could be clearly distinguished**.
- **No dedicated karaoke/highlight control** — no "highlight colour",
  "active word fill", or per-word timing control in Basic, Presets or
  Animation. Fill recolours the whole line only.
- Manual captions carry only line-level timing, so true word-synced karaoke
  needs auto captions (word timings) — which is sign-in gated. **Genuine
  word-synchronised karaoke highlighting remains UNVERIFIED.**

## 5. Editing captions — works fully as a guest

- Captions panel lists each caption with start/end times, an "Add text"
  textbox + **Add** button; confirming creates the next 3-second slot;
  **"+ Add"** row at the bottom; **Merge** button between adjacent entries;
  each entry has ▶ play + 🗑 delete in edit mode; start/end become editable
  textboxes in edit mode.
- **Caption track:** own track **above the video track**, orange **CC** track
  icon; first clip orange, selected clip teal/blue.
- **Split (Ctrl+B):** divides timing only — **both halves keep the full
  merged text**; words are not split. Shortcuts dialog also lists
  "Split sentence — Enter", "Text wrap — Ctrl+Enter", Play/pause Space,
  Delete Backspace/Delete, Undo Ctrl+Z, Redo Ctrl+Shift+Z, timeline zoom
  Ctrl +/-, "Zoom to fit — Shift+F".
- **Merge:** concatenates texts **with no space inserted**
  ("Hello, welcome to this videoDefault").
- **Re-time by numbers:** typing a new start time works (00:03:00 →
  00:04:00 left a 1 s gap; timeline clips moved to match). Drag-edge
  re-timing NOT tested (clips only a few pixels wide at the zoom used).
- **Delete:** per-caption 🗑 + Delete key.
- **Batch apply:** "Apply to all" in Basic (checked by default), Animation
  popup (unchecked), Presets. Whether a Presets style applies to every
  caption or only the selected one was not conclusively established.

## 6. Text vs captions — two separate browsers

- **Captions:** timed list tied to a dedicated caption track (start/end,
  Add/Merge, property rail Presets/Basic/Animation, karaoke-style effects).
- **Text:** separate panel for free-standing text layers; tabs Templates
  and Effects; Basic ("Add heading", "Add body text"); filter chips
  All / Commercial. Template categories: Trending, Vision Board🎨, Classic,
  Hits, B.Duck, Nailoong💛, Free Fire🔥, Icons, Title. Effects categories:
  Trending, Black Friday, Christmas🎄, Classic, Hits, B.Duck, Food,
  Textile Art, Manuscript. Title/lower-third graphics, no timecodes,
  no Merge, no caption track.
- Caption property rail also has **Text to speech** and **AI avatars** tabs.

## 7. Everything else caption-related

- **Subtitle import:** .srt, .ass, .lrc. Top row of Captions panel: CC
  (auto captions, purple diamond), keyboard (caption list), cloud ("Upload
  caption file"), expand (fullscreen caption editor). Clicking the cloud
  icon did NOT open a file picker in this session — import flow untested.
- **Caption export:** footer download-arrow icon, tooltip "Export
  captions" (hovered only, not clicked).
- **Translation:** footer "Translation" icon (A with arrow) opens a
  "Translate captions" dialog: From: English, To: "Select a language",
  note "Translation powered by Volctrans", Translation button (disabled
  until a target is chosen). Whether it creates a second bilingual track
  or replaces text: untested.
- **Transcript panel:** "Transcribe — Generate a transcript from the video's
  speech. You can edit your video by editing the transcript." Controls:
  spoken language (English US), track to transcribe (Video track 1),
  teal Transcribe button. Not clicked.
- **Video Templates (left rail):** For You, Editor's Picks, 🎉New Year,
  Logo reveal, Intro, Outro, Daily VLOG, Travel VLOG, Gaming, Fitness,
  Collage, Slideshow, Promo, Business 16:9, Course Promo, Student,
  🎄Christmas, 🎁Christmas Promo, Business, Premium, Graduation, Lifestyle,
  TikTok, Aesthetic, Lyrics, Velocity, Friends, Memes, Effects, Celebrate,
  Fandom, Christmas🎄. Applying one inserts a placeholder "Add 4 videos"
  template clip.
- **Pro badges seen:** Auto captions Generate (Pro pill + diamond); CC icon
  (purple diamond); Karaoke Pop tile (small shield badge). Styles/Templates
  tiles showed no Pro badges; applying them produced no paywall prompt.
  Welcome modal advertised "Go Pro for an ad-free experience, no watermarks,
  and advanced AI tools" — **no watermark was visible** on the guest preview.

## 8. What remains untested (needs a signed-in account / Pro)

Auto-caption generation + word timings; true karaoke word-sync; drag-edge
re-timing; SRT/ASS/LRC import; caption export format; translation output;
transcription; whether any of these are Pro-gated at export.

## 9. What this means for Cupcat (gap analysis)

- CapCut's animation model is **four slots: In / Out / Loop / Captions** —
  the fourth slot is the caption-specific, mostly word-level family.
  Cupcat has enter/exit/loop + reveal; its "Captions" equivalent is the
  library tab. CapCut has **~250 named animation entries** vs Cupcat's 116.
- CapCut has **no duration control** for caption animations either —
  length is tied to the caption clip. Cupcat's proportional timing
  (enter ≈ ⅓ of caption) is the same idea.
- CapCut's style tiles are **unnamed** (tile appearance only); Cupcat's
  templates are named. CapCut's template previews use the pangram
  "THE QUICK BROWN FOX".
- CapCut's font library is **260+ fonts**; Cupcat is limited to its bundled
  faces. CapCut's Fill/Stroke/Background/Shadow/Glow tabs map onto Cupcat's
  preset fields; CapCut has **no per-word highlight colour control** —
  Fill recolours the whole line, exactly like Cupcat's limitation.
- CapCut's karaoke is a **named animation family, not a dedicated mode** —
  and even in CapCut, per-word popping could not be clearly seen playing on
  a manual (line-timed) caption. True word-sync needs auto captions'
  word timings — the same dependency Cupcat's Travel/Fill highlight has.
- CapCut's editing model: own CC track above video; split divides timing
  only (text duplicated); merge concatenates with no space; re-time by
  numbers; "Apply to all" checked in Basic, unchecked in Animation.
- CapCut's auto captions: 23 languages, Pro-badged Generate, sign-in gated.
  Cupcat's whisper path is free/local and already returns word timings.
- CapCut separates **Captions** (timed) from **Text** (free layers) — the
  same separation Cupcat's CaptionsPanel vs Text page has.

## 10. Honest limits of this session

- Small browser window (~800×497 px) — panels overlapped, preview small,
  subtle animation effects hard to judge.
- Auto captions + word-sync karaoke unverified (sign-in + Pro gate).
- No export performed, no file uploaded, no account used — by design.
- Desktop installer not downloaded (no Linux app; Windows installer
  JS-gated and not fetchable by direct download on this VM).
- Nothing from CapCut was copied: no templates, styles, assets, logos or
  trademarked names. This file records observed behaviour only.

---

# PART 2 — CapCut PC (Windows desktop), 30 Nov 2026

## 11. Getting the installer

- The official site never starts the download in a cloud browser (Env 1
  and Env 2 tried; the download-guidance page just reloads). Direct curl
  of capcut.com/download variants returned 500/502.
- The real link was found inside the download-guidance page HTML:
  `capcut_capcutpc_0_1.2.36_installer.exe` on
  `sf16-web-tos-buz.capcutcdn-us.com` — downloaded by curl:
  **2,879,000 bytes, PE32 GUI, NSIS-3 stub installer.**
  SHA-256: `69dbc6f939bf4ac63a90dc56e1e9600b4d4284848a99c4190423c3f856c5961e`.
- **Signature VERIFIED with osslsigncode:** signer
  **Bytedance Pte. Ltd.** (Singapore, DigiCert Trusted G4 Code Signing
  RSA4096 SHA384 2021 CA1), timestamped by DigiCert; message digest
  matches (current == calculated). The file is genuine and intact.
- A third-party listing page offering a direct full-installer link was
  NOT used — its content did not pass a safety check.
- The installer is only a **stub (2.75 MB)**: it downloads the full app
  (~200 MB per CapCut's own docs) at install time.

## 12. Inside the stub (extracted with 7z — NSIS-3, 5 files, 4.5 MB)

- `$PLUGINSDIR/downloader_nsis_plugin.dll` — NSIS download plugin
  (telemetry host `mcs-v2-boot.capcutapi.com`).
- `$PLUGINSDIR/shell_downloader.dll` — the downloader. Contains the
  update config:
  `{"appSettingHost": "https://lv-api.ulikecam.com",
  "updateConfigKey": "windows_update", "appSettingAppId": "430651",
  "appSettingHostOversea": "https://editor-api-v2-boot.capcutapi.com",
  "updateConfigKeyOversea": "windows_update_oversea",
  "appSettingAppIdOversea": "423531",
  "teaReportHost": "https://mcs.zijieapi.com",
  "teaReportHostOversea": "https://mcs-v2-boot.capcutapi.com",
  "teaReportVersion": "1.0.4", "devicePlatform": "windows",
  "minDiskSpace": 400}`.
  It also calls `editor-api-sg.capcut.com/service/2/app_alert_check/`
  and `/service/2/desktop/device_register/`, and reads settings from
  `/service/settings/v3/?app=1`.
- `$PLUGINSDIR/res.zip` — installer UI skin only (buttons, banner,
  `i18n.json` with 30+ locales). `$PLUGINSDIR/System.dll`,
  `$PLUGINSDIR/BgWorker.dll` — NSIS support DLLs.
- The settings API (`editor-api-v2-boot.capcutapi.com/service/settings/
  v3/?app=1`) DOES answer (734 generic keys), but contains no
  `windows_update_oversea` entry and no package URL. Variants tried
  (`?app=423531`, `?aid=423531`, `?app_id=423531`,
  `?aid=423531&app_name=capcut`, POST with JSON body) all returned the
  generic blob or empty settings. The exact signed/param'd request the
  stub makes could not be reproduced — the direct full-app download URL
  was NOT recovered.

## 13. Trying to run it — Wine, and where it stopped

- **Wine 9.0 installed** (`wine64` 9.0~repack-4build3, Ubuntu 24.04);
  prefix `~/.wine-capcut` (win64) initialized successfully under Xvfb.
- **The stub is 32-bit (PE32, Intel 80386)** and needs wine32:
  running it under wine64 fails with
  `failed to load L"\\??\\C:\\windows\\syswow64\\ntdll.dll"
  error c0000135` (no 32-bit system dir without wine32).
- **`apt-get install wine32` FAILED (exit 100)** with
  `pkgProblemResolver::Resolve generated breaks`. Root cause, verified
  with the debug resolver: the VM image ships a custom-patched
  **libzstd1:amd64 `1.5.5+dfsg2-2build1.1+hatch2`**, while the archive's
  i386 libzstd1 is `1.5.5+dfsg2-2build1.1`. Multiarch requires the amd64
  and i386 versions of a shared library to match exactly, so
  libzstd1:i386 cannot be installed — and downgrading the amd64
  libzstd1 would break dpkg, systemd and libsystemd0, which depend on
  it. Forcing that downgrade would risk the VM itself, so it was NOT
  attempted.
- **WineHQ 11.0 checked and also blocked:** its `wine-stable` package
  depends on `wine-stable-i386` — the same i386 wall.
- **Result: CapCut PC cannot run on this Linux VM.** The stub, Wine
  64-bit and the prefix are all ready; the single missing piece is
  32-bit Windows support, which this VM's patched system library
  makes uninstallable. This is a property of the VM image, not of
  CapCut — on a normal Windows PC the same installer runs normally.

## 14. What the desktop would still have needed

Even with the app running, desktop auto captions (the one thing the
web study could not verify) would still need a CapCut sign-in, and
Generate is Pro-badged in the editor — so word-timing karaoke could
not have been verified without the user's own CapCut account, which
was never an option. The desktop caption UI (styles, animations,
templates) is the same system already documented from the web editor
in §§1–9; the desktop adds local rendering, the full template
library and offline use, not a different caption model.

## Part 3 — Second-pass deep observation (30 Nov 2026, signed-in session the user left active)

Session: the user took over the browser himself (11:33–11:50 UTC) and signed into CapCut; the agent did not sign in and entered no code. The original guest project was lost when its tab was closed (unsaved guest work). Project `7561F75C-5100-424A-B5AF-32A251A5B07E`, test caption "Watch this pop" 00:03:00–00:12:00, font size 24. Nothing exported, published, posted or paid for.

### Auto captions — Generate ran 3 times, produced ZERO captions
- Captions panel → Auto captions → English (US) → Generate. No sign-in modal, no Pro paywall in this signed-in session.
- Run 1: "Generating... 14%", 30 s wait → panel back to idle, no captions, no error. Run 2: "Generating... 10%", 20 s → same. Run 3 (after a second stock clip added, timeline 46 s): "Generating... 10%", 45 s → same.
- Transcript diagnostic: Transcribe → "Transcribing... 14%", 45 s → idle, no transcript. Speech was verified present (clear English voiceover, woman in a car). Account showed "✦ 0" credits in the top bar.
- Reason UNCONFIRMED — do not treat "0 credits", silent Pro/credit gating, or ASR service failure as confirmed; they are hypotheses only. Word-level timing/highlighting from auto captions remains unobserved.

### Captions tab — actually ~69 entries incl. None (the first pass's ~42 was a subset)
Full inventory read from the grid: None, Zoom Out, Spring, Bounce Out, Rotational Color Cast, Iridescence, Ripple, Shine II, Ripple II, Border pop-up Ⅱ, Multiline Combo, Border Pops Up, Flip Discoloration, Messy Stack, Waveform Sweep, Yellow Shell, Typing, Red Stack, Verbatim Color, Text Cluster, Highlighting, Beats, Big Firm, Teleportation, Random Combo, Clockwise, Main Subject, Underscore, Interlace Slide, Side Insert, Flip, Layered Fade, 2 Plus 1, Cross Combo, Multi Fonts, Graded Swap, Shimmer, Highlight Slide, Random Paste, Combo Paste, Quick Erase, Bracket Typing, Feather, Glitch Shift, Expand, Line-by-line Discoloration, Karaoke Pop, Green Text, End Color Change, Word Zoom, Flashback, Color Change & Zoom, Word Shrinking, Verbatim Color II, Caption Scroll, Twist, Color Overlay, Multiline Combo II, Border pop-up Ⅲ, Background Fade, Slight Stretch, Spin and bounce, Word Amplification II, Shake left and right, Phrase Zoom in, Zoom in & Color up, Copybook.

Observed behaviour (test caption "Watch this pop", ~0.3–2 s in unless noted):
- **Karaoke Pop** — word-by-word: active word highlighted in GREEN and pops; earlier words stay white, later words not yet shown (1.4 s in: "Watch" white, "this" green).
- **Word Shrinking** — word-by-word: only the active word shown, in green; the word shrinks as it is used up (0.3 s in: only "Watch", green).
- **Bracket Typing** — word-by-word typing: current word shown inside square brackets (1.3 s in: only "[ Watch ]").
- **Zoom in & Color up** — word-by-word: active word zooms larger and turns bright green, others stay white and normal size (1.5 s in: "Watch" white, "this" large bright green, "pop" white).
- **Flip Discoloration** — word-by-word (1.07 s in: only "Watch" visible).
- **Iridescence** — single word at a time with the others hidden, cycling irregularly (3:15 only "Watch", 5:00 nothing, 5:17 only "pop"); clean word order not established.
- **Line-by-line Discoloration** — LINE-by-line, not word-by-word: active line turns YELLOW, other line stays white (1.6 s in: "Watch this" yellow, "pop" white).
- **Color Change & Zoom** — whole-line: both lines change colour to yellow and zoom larger at once (0.6 s in).
- **End Color Change** — final word/line recoloured yellow, rest stays white (0.5 s in: "Watch this" white, "pop" yellow).
- **Spin and bounce** / **Ripple** — whole-line motion (no colour/size change in stills).
- **Highlight Slide** — unclear from a still (the slide is a motion; full first line visible in white at 0.8 s).
- **Rotational Color Cast** — never clearly observed (seek failed once; second attempt played past the caption).
- **Highlight colour / active-word fill: YES, visible while playing.** Active word = GREEN (Karaoke Pop, Word Shrinking; bright green + enlarged in Zoom in & Color up). Active line = YELLOW (Line-by-line Discoloration); final word = YELLOW (End Color Change); whole caption = YELLOW (Color Change & Zoom). No user-facing control to choose the highlight colour was found; Basic Fill recolours the whole line, not the active word.
- Captions-tab effects have no duration control of their own; they run for the whole caption length, word/line progression spread across it. The Captions tab shares the Animation popup's bottom row (In/Out duration, Loop duration, one "Apply to all" checkbox, unchecked by default) — no separate Captions-specific Apply to all. Apply-to-all with multiple captions untested (only one caption remained on the timeline).

### Combination — In + Loop + Captions on one caption
Applied Pulse (Loop), then End Color Change (Captions), then Type 1 (In) to the same caption. At 0.5 s in, the full line was visible in white and "pop" was WHITE (not yellow) — whereas End Color Change alone had shown "pop" yellow at the same point. The most recently applied In effect dominated what was visible at the caption start; the Captions colour change did not show at the start in the combined state. Loop pulsing could not be confirmed from stills. Combined state later in the caption unobserved (playback would not continue from 00:03:15). The three effects are stored one per sub-tab, but they did not all show at once at the caption start.

### In / Out / Loop — quick pass (one line each)
- **In tab — about 110 entries** (first pass said ~78 — undercounted). In/Out duration set to 3 s for these so the entrance was visible mid-flight: Karaoke (full line visible at 0.5 s with a white block/caret after the final letter; mid-entrance not captured); **Type 1** — typewriter, letters appear one by one left to right (0.3 s into a 2 s entrance only "Wa"); **Type 3** — typewriter variant (about half a 3 s entrance only "Watch"); **Bounce In** — whole line bounces in as one line (full text present at ~22% of the entrance); **Spring** — whole line springs in (full text at ~22%); **Wave in** — word-by-word wave entrance (~22% only "Watch"); **Glitch** — RGB-split distortion as it enters (not legibly readable at 0.2 s); **Pop Up** — pops/scales in from nothing (not yet visible at 0.03 s); **Bouncing Letters** — per-LETTER, each letter bounces into place (letters scattered mid-bounce at ~22%); **Sparkle Trail** — text trails in with sparkles ("Watc" just appearing with sparkles at 0 s); **Gold Wings** — line appears with golden wing decorations (wings not distinct at small preview size).
- **Out tab — about 70 entries incl. None.** Exits happen in the caption's final 0.5 s at default duration and were NOT captured in playback; tile thumbnails were still loading when the tab opened — so Out behaviours below are from tile names + the matching In effects, NOT observed playback: Bounce Out (whole line bounces out), Spring (springs out), Blow Away (letters scatter off as if by wind), Random Typewriter (letters removed one by one in random order), Hyperzoom (zooms out extremely fast), Fade In (listed under Out — fades away, opacity to zero).
- **Loop tab — about 89 entries** (observed ~3–7 s in; Loop duration 0.5 s default): Pulse (gently scales up/down continuously), Wave (continuous undulating motion), Wobble (continuous side-to-side), **Neon Flicker** (whole line in bright neon cyan/blue with flickering glow — colour change visible in a still), Dance (continuous bouncing/dancing), Jiggle (small rapid jiggle), Wavy Glow (soft undulating glow; plain white in the sampled frame), Shake ("Pink Blue Shake": shakes with pink/blue fringing/chromatic aberration), **Font Cycle** (typeface cycles through different fonts as it plays; script/decorative font at 10:24), **Audio Wave** (scales/bounces in sync with the audio waveform), **3D Text Flip** (flips in 3D around an axis; mid-flip at 7:22 with only "Wa" legible). Loop motions are not visible in stills except where noted.

### Duration controls — CORRECTED (first pass said none found)
- **"In and out motion duration"** — default 0.5 s, settable via spinbutton + slider in the Animation popup's bottom row; set to 3.0 s and it persisted (still 3.0 s when the Out tab was opened later). Governs both In and Out. Setting it to 2 s lengthened the Type 1 entrance (only "Wa" at 15% through). **Setting the duration BEFORE clicking a tile is reset by the tile click (restores 0.5 s); setting it AFTER clicking the tile sticks.** The first pass missed it because the narrow window had cut the bottom row off.
- **"Loop duration"** — separate control in the same bottom row (slider + spinbutton, default 0.5 s); the duration of one loop cycle.
- The bottom row (In/Out duration, Loop duration, "Apply to all") is the shared popup footer across all four sub-tabs.

### Implications for the Cupcat port (reconcile before coding)
- The Captions tab is ~69 entries, In ~110, Out ~70, Loop ~89 — the port plan's 256 mapped rows are incomplete; fold in the new names (Shine II, Ripple II, Border Pops Up, Typing, Verbatim Color, Highlighting, Teleportation, Underscore, Multi Fonts, Shimmer, Glitch Shift, Word Zoom, Flashback, Verbatim Color II, Caption Scroll, Color Overlay, Word Amplification II, Shake left and right, Phrase Zoom in, Copybook, etc.).
- **Green/yellow active-word COLOUR is impossible in Cupcat** (no per-word colour channel — the reveal shader can only brighten ×1.3 / dim to 0.45 alpha). The portable parts are the motion + pop + zoom + brighten/dim. Karaoke Pop, Zoom in & Color up, Word Shrinking, Bracket Typing map to reveal-knob + word-fx work; their colour half stays IMPOSSIBLE with a brighten stand-in.
- **Add duration controls** (new Cupcat feature): In/Out duration + Loop duration, with the set-after-tile rule.
- **Combination rule:** In dominates at caption start; Captions colour change does not show at the start when combined. The 4-slot merge-apply design must respect this ordering.
- **Out exits stay name-derived** (unobserved) — flag them as such in the port.
- Apply the Captions-tab spec's flip register (§44) where this observation settles a verdict (e.g. Line-by-line Discoloration confirmed line-scope; End Color Change confirmed final-word yellow; Bracket Typing confirmed word-scope typing).

## Part 4 — Third-pass proper deep dive (30 Nov 2026, 12:34–13:12 UTC)

### Voice check — the "no voice" explanation does NOT hold for these clips
- t6 clips (timeline 00:46:02) were LISTENED to: Clip 1 (woman in green jacket, beauty ad) — clear spoken English voiceover ("The day that's going to change everything, because I finally got this… My leg here now takes a lot longer time to grow back…"). Clip 2 (man, belt ad) — clear spoken English (woman's voiceover continues, then a man's voice: "Are you still using the same belt? Well, it's definitely time for a change…"). Check was by listening to playback — no separate audio track or waveform/level meter was distinctly visible; audio is embedded in the video clips.
- Some stock "interview"/"podcast" clips DO have no speech: a man in a white t-shirt (00:13:27) played music only although he appears to speak/mime; a man in a brown jacket (00:10:18) played a song (repetitive lyric "Me too"). But the clips used for the auto-captions attempts had speech.
- **Auto captions retry (t7, new project "202611301740", timeline 00:50:11 — three clips incl. the verified-speech green-jacket woman): Generate → "Generating... 10%" → after 45 s back to idle, ZERO captions, no error. FOURTH zero result.** Reason still UNCONFIRMED (account shows "✦ 0" credits; silent Pro/credit gating or ASR-service failure are hypotheses only). Word-level timing from auto captions remains unobserved.

### Captions tab — all 67 entries tested on a 10-word caption
Test caption: "Watch this pop and see how the words come alive" — 10 words, 00:03:00–00:12:00 (9 s, ~0.9 s per word), font size 12 (wraps to 3 lines; last line at the very bottom edge of the frame). In/Out duration reset to 0.5 s, Loop set to None, so the caption was effectively clean. Each tile click seeks to 3:00 and starts playback; each effect observed at a mid-to-late point (sampled timecode per effect). Preview is a narrow portrait strip (window fixed 839×553); crop-and-scale inspection was used where the small view was not legible.

**Word-by-word (only the current word, or a small group, shown/highlighted at a time):**
- Zoom Out — each word starts large and zooms out (shrinks); at ~71% current word "word" was large, by the end last word "alive" was small.
- Spring — only the current word shown, springing/bouncing into place; at ~70% "words" was the visible word.
- Bounce Out — words bounce out (exit) as they are used; at ~57% not clearly legible; at the end last word "alive" was visible.
- Iridescence — one word at a time with a rainbow/iridescent shimmer; words appear and fade, with gaps where nothing is shown (at ~68% no word visible). Irregular; no clean word order.
- Flip Discoloration — each word flips (rotates) and changes colour; slow — at ~12% only "Watch", at ~46–48% only "Watch this".
- Messy Stack — words stack up in a messy pile (overlapping, varied angles); at ~71% top word "words" was legible, earlier words hidden underneath.
- Waveform Sweep — words revealed as a wave/waveform sweeps left to right; at ~23% only "Watch this pop" was visible.
- Yellow Shell — whole line shown; current word ("the" at ~68%) highlighted in YELLOW (a yellow shell/background around the active word).
- Typing — typewriter, letters one by one left to right; at ~60% it read "Watch this pop and see how the wo" (mid-word "wo"); text sits on a black background box.
- Red Stack — words stack up and are shown in RED; at ~71% "HOW THE WORDS" were visible in red.
- Verbatim Color — whole line shown; current word ("the" at ~70%) recoloured YELLOW (text colour, no background box).
- Text Cluster — text shown in clusters, one group at a time; at ~71% only current word "THE" was legible, in GREEN.
- Highlighting — whole line shown; one word highlighted YELLOW (the active word); sampled frame showed yellow on the last word "alive" at ~68% through — the highlight may follow the video's actual speech rather than the caption's word timing, or the word was misread at this size.
- Beats — words pop/bounce in on the beat; slow — at ~46% only "Watch this" was legible.
- Big Firm — each word shown BIG and FIRM (large, bold) one at a time; at ~72% "COME" was the visible word, large and bold.
- Teleportation — cumulative; each word TELEPORTS in (appears instantly at its final position, no slide/fade); at ~60% words 1–7 were visible.
- Random Combo — each word animates with a randomly chosen effect; at ~70% "THE WORDS" were visible in varied sizes/positions.
- Clockwise — each word ROTATES clockwise into place; at ~12% not clearly legible (first word mid-rotation).
- Main Subject — the "main subject" (key) words are emphasised; at ~57% "SEE HOW" were shown in a gold/yellow tint.
- Interlace Slide — words SLIDE in from alternating sides (interlaced); current word highlighted YELLOW; at ~58% "words" was the yellow word.
- Side Insert — each word INSERTED from the SIDE (slides in horizontally); at ~69% "SEE HOW" were the visible words.
- Flip — each word FLIPS (rotates/flips over, like a card) into place; at ~68% "HOW THE" were visible.
- Layered Fade — words FADE in, layered; at ~69% "THE WORDS COME" were visible (earlier words had faded out).
- 2 Plus 1 — words shown in a "2 plus 1" grouping (two words, then one); at ~70% "THE WORDS" were visible.
- Cross Combo — words CROSS over each other; current word highlighted YELLOW; at ~71% "words" was the yellow word.
- Graded Swap — words SWAP (exchange positions), graded/gradual; at ~72% "THE WORDS" were visible.
- Random Paste — words PASTED in a RANDOM order (not left-to-right); at ~68% "SEE" and "WORDS" were visible in YELLOW (out of order).
- Combo Paste — words PASTED in (a combination of paste styles); at ~68% "THE WORDS" were visible in YELLOW.
- Bracket Typing — current words shown inside SQUARE BRACKETS [ ] and typed letter by letter; at ~71% the bracket read "[ see how the wo ]" (words 5–8, "wo" partially typed).
- Glitch Shift — text GLITCHES and SHIFTS (RGB-split, horizontal displacement); at ~59% "Watch th" was the legible (glitched) text.
- Expand — words EXPAND (grow larger / spread out); at ~71% "how the words" were visible, expanded.
- Karaoke Pop — cumulative; each word POPS in (bounces/scales in) karaoke-style, active word highlighted GREEN; at ~71% words 1–7 were visible (green not clearly distinguishable in this frame at this preview size; second pass showed "this" green at 1.4 s).
- Green Text — ACTIVE word shown in GREEN; at ~69% "the" was the green word.
- End Color Change — END word changes colour to YELLOW; at ~71% "come" was yellow (second pass: "pop" yellow at 0.5 s on the 3-word caption). Whether "end" means the last word of the caption or of the line was not fully resolved.
- Word Zoom — ACTIVE word ZOOMS (enlarges) and is coloured YELLOW; at ~79% "WORDS" was large and yellow.
- Color Change & Zoom — words in progress CHANGE COLOUR (to yellow) and ZOOM (enlarge); at ~71% "see how the words" were yellow and zoomed, earlier words white and normal size.
- Word Shrinking — cumulative; ACTIVE word is GREEN and SHRINKS (gets smaller) as it is used up; at ~72% "the" was green and shrinking.
- Verbatim Color II — current words/phrase coloured YELLOW; at ~69% "the words come" were yellow (a wider group than Verbatim Color, which coloured a single word).
- Caption Scroll — caption SCROLLS (text scrolls/moves); at ~69% "the words come" were visible in white on a BLACK background box.
- Background Fade — BACKGROUND behind the text FADES in (a coloured background box); at ~69% "see how the words" were in white on a PURPLE/MAGENTA background.
- Slight Stretch — active word SLIGHTLY STRETCHED (horizontally elongated); at ~69% "words" was the visible word, slightly stretched.
- Spin and bounce — words SPIN (rotate) and BOUNCE (up and down) into place; at ~71% "see how the words" were visible in white (motion not captured in a still).
- Shake left and right — text SHAKES left and right (rapid horizontal vibration); at ~69% "pop and see how the words" were visible in white (motion not captured in a still).
- Phrase Zoom in — phrase by phrase; current PHRASE (a group of words) ZOOMS IN (enlarges); at ~71% "the words come" was the zoomed-in phrase.
- Zoom in & Color up — ACTIVE word ZOOMS IN (enlarges) and COLOURS UP (turns bright GREEN); at ~79% "words" was large and bright green.
- Border pop-up Ⅱ — whole line in ALL CAPS with a border; active word ("THE" at ~68%) highlighted with a TEAL/CYAN background.
- Border Pops Up — whole line in ALL CAPS with a border; active word ("THE" at ~71%) highlighted with a TEAL/CYAN background; looked the same as Ⅱ in the sampled stills.
- Border pop-up Ⅲ — whole line in ALL CAPS with a border; active word ("THE" at ~68%) highlighted with a PURPLE/MAGENTA background (this is what distinguishes Ⅲ from Ⅱ).
- Word Amplification II — whole line; full sentence shown and ACTIVE word AMPLIFIED (enlarged) within the line; at ~71% the full line was visible and the amplification was not strongly distinguishable at this preview size.

**Whole-line (full sentence shown; the effect is a motion, background, typeface or line-level colour):**
- None (baseline) — plain white text, full sentence, no animation.
- Rotational Color Cast — whole line; full sentence shown in white at ~72% and at the caption end; no distinct colour change was visible — the rotating hue was not clearly distinguishable at this preview size.
- Ripple — whole line in white; words ripple/wave (a wave motion across the line) — not visible in a still.
- Shine II — whole line in white; a shine/glint sweeps across the text — not visible in a still.
- Ripple II — whole line in white; a wave/ripple motion — not visible in a still.
- Multiline Combo — multiline; full sentence in white across multiple lines; the "combo" (different animations per line) was not distinguishable in a still.
- Multiline Combo II — multiline; full sentence in ALL CAPS across multiple lines; at ~68% "WATCH THIS / SEE HOW / THE" were visible.
- Multi Fonts — whole line; words rendered in MULTIPLE FONTS (different typefaces); at ~69% the caption was in ALL CAPS in a bold condensed sans-serif.
- Shimmer — whole line; full sentence shown and it SHIMMERS (sparkles/glitters); at ~35% the sentence was visible; in a still it reads as plain white text.
- Highlight Slide — whole line; a HIGHLIGHT (a dark/black background bar) SLIDES across the line left to right, and the words under it are white-on-black; at ~79% the bar covered most of the line. This resolves the second-pass uncertainty (where no highlight was evident at 0.8 s).
- Underscore — whole line in white with an UNDERSCORE (horizontal underline) drawn beneath the words.
- Quick Erase — whole line in white; text is QUICKLY ERASED (wiped away); the erase is a wiping motion.
- Feather — whole line in white with FEATHERED (soft, slightly blurred) edges.
- Flashback — cumulative; words FLASH and earlier words FLASH BACK (reappear); at ~69% words 1–8 were visible in white.
- Twist — whole line in white with a TWIST (text twisted/rotated at an angle); at ~68% the sentence was visible, slightly twisted.
- Color Overlay — whole line; full sentence overlaid with a COLOUR (YELLOW) — the whole visible text is yellow, not just the active word.
- Copybook — whole line; full sentence shown in a COPYBOOK (handwriting) font.

**Line-by-line:** Line-by-line Discoloration — each LINE changes colour to YELLOW as it is spoken; at ~71% line 1 ("Watch this pop and see") was YELLOW and line 2 ("how the words come") was WHITE.

**Active-word highlight colours (fixed by the effect; no user-facing highlight-colour control exists):** YELLOW — Yellow Shell, Verbatim Color, Verbatim Color II, Highlighting, Interlace Slide, Cross Combo, Random Paste, Combo Paste, End Color Change, Word Zoom, Color Change & Zoom. GREEN — Karaoke Pop, Text Cluster, Word Shrinking, Green Text, Zoom in & Color up. TEAL/CYAN background — Border pop-up Ⅱ, Border Pops Up. PURPLE/MAGENTA background — Border pop-up Ⅲ, Background Fade. Basic Fill recolours the whole line only.

### Combination re-test (full caption) — In + Loop + Captions do NOT visibly combine
Applied to the same caption: In = Type 1, Loop = Neon Flicker, Captions = End Color Change (In/Out duration stayed at its 0.5 s default; the duration spinbutton was not present when the Captions tab was active). At ~23% (00:05:11) the caption was plain white, the full line shown; no neon cyan and no yellow. At the caption end (00:12:00) the caption was plain white and the last word "alive" was white, not yellow; still no neon cyan. **Conclusion: the three do NOT visibly combine. The In effect's output (plain white after the typewriter entrance) is what is seen; the Loop and Captions effects do not show in the combined state** — even though each shows clearly on its own (Neon Flicker alone = bright neon cyan/blue; End Color Change alone = yellow end word). Caveat: Neon Flicker is intermittent, so a brief "on" phase could have been missed between sampled frames; but the Captions yellow, which should be steady at the caption end, definitively did not show. This confirms and extends the second-pass combination finding (which only sampled the caption start).
**→ Port consequence: the 4-slot merge-apply design (port plan Phase 2) is DROPPED. Cupcat keeps one animation per caption (its existing model) with the four tabs as four browsers to pick one effect from — which matches CapCut's observed behaviour better than a merge.**

### Duration / Apply to all — unchanged from pass 2
Captions effects have no duration control of their own; they run for the whole caption length. "In and out motion duration" (default 0.5 s) controls In/Out; "Loop duration" (default 0.5 s) is a separate control for one Loop cycle; both sit in the Animation popup's bottom row with a single "Apply to all" checkbox (unchecked by default) shared across In, Out, Loop and Captions. The multi-caption "Apply to all" animation test was NOT done (only one caption remained in t6). One run applied the wrong tile ("Flip" matched "Flip Discoloration" by substring); re-done with an exact-name match; both tiles are reported above.

### Still unverified
The reason auto captions return zero (no error is shown); the exact "end" definition for End Color Change; the multi-caption "Apply to all" animation batch-apply; the Out-tab exits in playback (described from tile names in the second pass, not directly observed).
