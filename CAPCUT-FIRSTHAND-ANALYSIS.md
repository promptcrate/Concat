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

## Part 5 — Effects, transitions, text animations, footage animations (pass 4, 30 Nov 2026, 19:16–19:41 PKT, 25 min, signed-in session user9810913579853, project "202611301740", editor tab t7)

Timeline: two stock clips back to back — man in white t-shirt (00:00–00:13:27) + man in brown jacket with headphones (00:13:27–00:24:15), total 00:24:15. Third clip (woman green jacket) lost during effects work — two Ctrl+Z undid more than the effect drags. Heading text clip ("Add heading") added at 00:11:17. Window 839×541, panels overlapped, portrait preview a narrow strip.

### (a) EFFECTS
Panel: two tabs "Video effects" and "Body effects", filter chips + "View all" per category. Clicking a tile does NOT apply it. Dragging a tile onto the timeline (or onto the preview for some look effects) applies it as a short (~1–2 s) purple clip on a dedicated effects track at the drop position (drop lands where dropped, not at playhead). Ctrl+Z removes last applied effect; undo also moves playhead back a couple seconds. Space toggles play/pause but unreliable when a panel has focus; on-screen play button inconsistent.

Video effects — 22 categories, 10 per row (View all may show more):
- Trending: Swing, Throb, Whiplash, Horizontal Flash, Silky Smooth, Ripples Clear, God Rays, Negative Graffiti, Multi-screen Pop, Blink Open.
- Black Friday: Phone Swag, Sales Season, Black Friday, Monochrome Move, Chromatic Pulse, Dark Cinema (listed twice), Money Blooms, Money Wind, Money Falling.
- New Year: Gold Star Bloom.
- Classic: Swing, Super-large Spot, Colorize B&W, Square Blur, Blink, Six Screens, Strong Sharpen, Halo Blur, Four Screens, Motion Blur.
- Hits: Whiplash, Fault Freeze, Old Footage, Film Frame, Rolling Film, Faulty Signal, Cross Split, Golden Bigbang, Vignette Flash, Starburst.
- B.Duck: B.Duck Tropical, B.Duck Likes, B.Duck Splat, B.Duck Pop Up, B.Duck Peeking, B.Duck Tennis, B.Duck Potion, B.Duck Soccer, B.Duck Jogging, B.Duck Hello.
- Intro & Outro: Flip Zoom, Recommendation, Copy Replace, Whiplash, Protruding Post, Faint Jitter, Grim Dust, Silky Smooth, 3-Shot Slam, 4-in-1 Square.
- Wild Pics: Flex Cloning, Spin Unstack, Snapshot Impact.
- Party: Slash Vibration, Pulse 2, Light Burst, Color Strobe, Tremor Strobe, Shock Shift, Jitter Blur, Light Streaks, Sliding Mirror, Purple Negative.
- Motion: Swing, Box-in Swipe, Nailoong Printer, Triplet, Throb, Polaroid BG, CRT Flicker, Paparazzi Flash, Floral Mirror, Marker Mashup.
- 3D: Prism Mirror, CRT Screen, Magic Library-In, Long Queue, Offcolor Copies, Stock Chart, Multi Photo, Wheel Gallery, Popping Cards, Earth Zoom-In.
- Light: Horizontal Flash, Psyche Echo, Alien Mutant, Quartered Chaos, God Rays, Beam Wave, Sunray Orbit, Stellar Cluster, Flood Scanning, Candleflames.
- Retro: Negative Graffiti, Xmas Photobooth, Vignette Screen, Vignette Jitter, Leak, Film Markers 2, Film Overlay, TV Beats, Leak 2, TV Crackle.
- Glitch: Datamosh, Strange Heatmap, Pixel Outline, Mosaic Recomposition, Dispersion Fault, Mosaic Restore, Mosaic Flattened, Wormhole Grid, Color Distortion, RGB Punch.
- Distortion: Ripples Clear, Convex Glitch, Chain Twist, Woozy Mesh, Fluid Shock, Drop Sway, Colorful Twist, Luminous Whirl, Trippy Ripples, Kiss Sticker.
- Decor: Rainbow Neon, Caution Tapes, Point Frame, Doodly Stars, Snow Mist, Heart 2 Heart, Social Media, Boxy Confetti, Gothic Frame, Thousand Thunder.
- Pet: Big Eye Mosaic, Cute Twins, Thermal Vision, Birthday Doodle, Pet Mitosis, Tumbling In, Fisheye Cutie, Pet Outline.
- Screen: Betamax, MV Cover, Graphic 3, DVD, Lo-Fi, B&W VHS, Night Watch, Car Window 2, Camcorder, 1998.
- Sparkle: Dreamland 4, Glitter Drift, Glitters Fly, Star Fireflies, Polychromatic, Glitter Fall, Diamond Stars, Plankton Sparks, Dreamy Halo, Romantic Glitter.
- Texture: Painting, Flame Wielder, Paper Slideshow, Neon Outline, Folds 4, Paper On Bricks, Halftone Circle-In, Heat Texture, Doodle Diary, Poison Green.
- Comics: Pop, Warning, Question Marks, Splice, Like, WOW, Fire Edges, Oh My God, Trio, Super Like.
- Split: Multi-screen Pop, Multi Split, Stack Worm, Film Bleach 4x, Six Screens, Quartet Flash-In, Polaroid Shake, Stack Twist, Alt. B&W, Destructured Cube.
- Repeats across categories: Swing, Whiplash, Throb, Silky Smooth, God Rays, Negative Graffiti, Ripples Clear, Multi-screen Pop, Six Screens, Horizontal Flash, Dark Cinema.

Body effects — 10 categories:
- Trending: One-way Shift, Partial Blur, Face Glitch, Electro Border 2, Fragment Clone, In My Heart, Distorted Strip, Rainbow Fluid, Light Trails, Infinite Echoes.
- Pro: Flame Outline 2, Paper Stroke, Fan Out, Fragment Clone, Infinite Echoes.
- Hits: Stars Orbit, Figure Glare, Stellar Aura, Stellar Burst, Vibrant Star Power, Fluorescent Kitty, Streamer Stroke, Speed Streaks, Ghost, Hellfire.
- Clone: Quick Cloning, Clone Snap, Divine Clones, Clone Pull, Rotary Cloning, Clone Spring, Clone Sway 2, Colorama Clone 2, Springy Clone, Emotional Freeze.
- Glowing lines: Whirlpool, Totem, Technology 1, Smashed Heart, Lightning Explosion, Musical Notes 2, Flame Trails, Shape Trails, Star Trails, Shape Trails 2.
- Stroke: Sketch Border, Neon Figure, Dotted Outline, Heart Outline, Cute Outline, Love Outline, Frame Scatter 2, Electro Border 2, Figure Glare, Faulty Frame.
- Hallucination: Elevator, Sparkly Danger, Buffering, Stars Orbit, Stellar Burst, Stellar Aura, Vibrant Star Power, Distorted Whirl, Axis Rotation, Chroma Diffusion.
- Superpowers: Red Veins, Violet Galaxy, Futuristic Lab 2, Happy New Year, Tiger Cub, Roaring Tiger, Face Glitch, Lightning, Eye Reflection, Tyndall Effect, Light Trails.
- Role: Unfair.
- Mood: Starry Vortex, Doodle Mood, Like, Laughing-crying, Angry, Departing Soul, Cool, Red Face, Crackling, Shy.

Behaviours tested: Old Footage (Hits) — B&W + halftone/dot grain, vintage film look; confirmed twice. Colorize B&W (Classic) — clean grayscale, no grain; removed cleanly with Ctrl+Z. Whiplash — no visible change in paused still; motion effect, playback-only, not confirmed in still. Square Blur — no visible change in still; not confirmed. Film Frame — no visible change in still; not confirmed. Face Glitch (Body, Trending) — short purple "Fac…" clip on effects track; no change in still; during brief playback a subtle horizontal glitch band across the man's forehead — intermittent/dynamic face distortion. Conclusion: look/colour effects visible in stills; motion/dynamic effects need playback, too brief to capture in a still.
Effect thumbnails: square ~70×70 tiles, sample still image — mostly a person (man dancing white/blue shirt; woman green top), city skyline (Whiplash = New York/Empire State), duck for B.Duck. Still images; same frame across ~25 min of screenshots — do NOT auto-play or loop. Hover-to-animate not tested. Many load lazily, grey placeholders ("pending") until loaded.

### (b) TRANSITIONS — 10 categories × 10 = 100
- Trending: Color Glitch, White Flash, Stretch, Vertical Blur II, Memory 2, Split, Black Fade, Bottom Left II, CW Swirl, Vertical Blur.
- Classic: Circle 2, Strobe, Flip II, Heart, Split, Superimpose, Blur, Open, Flip, Slide.
- Hits: Glare II, Cutout Flash, Ripped Outline, Negative Switching, Bubble Blur, Thermal Flash, Heat Rush, Fake Zoom, Paper Ball, Heat Swipe.
- B.Duck: B.Duck Dunk, B.Duck Berries, B.Duck Falling, B.Duck Snacks, B.Duck Bounce, B.Duck Maple, B.Duck Zoom, B.Duck Walk, B.Duck Race, B.Duck Pumpkin.
- Overlay: Gold Fire Wipe, RGB Motion Echo, Ink Drag, Ghost Wipe, Dissolve, Channel Jitter, Chromatic Shift, Neon Wave Zoom, Dissolve II, Film Grain Blur.
- Light: Gold Star Wipe, RGB Laser Wipe, Lunar Cover, Concentric Wipe, Glare, Voltage Shrink, Halo Pulse Wipe, Expanding Ring, Glowburst, Glow Line Slide.
- Movement: Santa Hat Drop, Diagonal Push, Helix Turn, Tilt Swap, Bottom Right, Iris Open, Flyover Swap, Door Turn, Top Left, Panel Spread.
- 3D: Gift Conveyor, Music Box Open, Four Panel Flip, Ribbon Bow Open, Glass Break, Card Flip, Mosaic Dissolve, Panel Hop Swap, Flip & Zoom, Kiosk Swap.
- Blur: Zoom Through, Disk Backspin, Sideways Blur, Vertical Slide, Woosh, Prism Merge, Color Waves, Spiral Turn, Mosaic, Wave Strip Wipe.
- Basic: Glitch Numbers, Tilt Card Swap, Gold Frame Expand, Arc Sweep, Blink, Shutter Slam, Card Flick, Block Knock, Space Flip, Arc Stripe Wipe.
Hint banner: "Drag and drop a transition between two clips on the timeline" (dismissed with OK). Applied to the join at 00:13:27 — small purple transition icon at the join; dragging a second transition onto the same join REPLACES the first. White Flash — brief white flash at the join (from name + thumbnail: person against white background). Circle 2 — circle wipe, next clip inside an expanding circle (from name + thumbnail: mountain inside a circle). Played across the join several times, but mid-transition frames (~0.5–1 s) were NOT captured — transition too brief, playhead timing imprecise (Space restarts playback from an earlier point; playhead drifted). Honest limit: join/icons/playback confirmed, no mid-transition frame frozen.
Transition thumbnails: square ~70×70, still sample image — person (man white shirt, woman, man grey) or landscape (mountain, field). Still images, no auto-play/loop; lazy grey placeholders.

### (c) TEXT animations (NOT captions)
Heading text clip ("Add heading") at 00:11:17; selecting it shows right rail Presets, Basic, Text to speech, AI avatars, Animation. Text Animation popup has THREE tabs only — In, Out, Loop — NO Captions tab (fourth tab is caption-specific). Bottom row: "☐ Apply to all" checkbox (unchecked default); duration controls below the fold in the narrow window. Text animation library is THE SAME as the caption animation library (identical entry names) — behaviour matches caption observations.
- In (~110 incl. None): None, Zoom In, Slide Right, Type 1, Type 3, Slide Up, Spin In 1, Wipe Right, Karaoke, Wipe Up, Wipe Left, Spin In 2, Flip and jump, Faulty text, Dissolve, Bounce In, Spring, Blur Wipe Left, Ribbon Unroll, Wave in, Dissolve Down, Concentrate, Glitch, Jolt Forward, Glitch Merge, Flutter, Inhale, Channel Shift, Blue Text Jolt, Pixel Gather, Flip Verbatim, Color Glitch, Slat Close, Random Bounce II, Star Build, Glitch Assemble, Glitch Jitter, Trouble Chromatic Aberration II, Shards Form, Sector Restore, Flash 2, Fault Flip, Pop Up, Comb Restore, Glitch Lock, Chromatic Aberration Tailing, Rgb Settle, Elastic Telescopic II, Pixel Light Up, Converge, Blur to the right, Shining Into, Typing Cursor, Sparkle Trail, Gold Wings, Rust Dust Wipe, Flipping, Crystal Build, Gold Spark Wipe, Laurel Glow, Verbatim Screw In, Shards Assemble, Glitter Gather, Glint Sweep, Random Fall, Spark Bar Rise, Orange Sparks, Rebound In, Prism Assemble, Crystal Sweep, Sparkle Trail (listed twice), Leap In, Bouncing Letters, Star Converge, Throw Out, Gift Light Rise, Golden Particle, Random Rise, Golden Spark In, Stroke Fill, Two-Step Zoom, Blue Glint Wipe, Flower Glow, Merging Shadows In, Spark Gather, Glitter Sweep, Star Stream, Blur to the Left II, Magnetic Blocks, Ice Spark, Gold Star Trail, Retro Typer, Star Trail, Slide Around, Crystal Wipe, Ember Sweep, Shard Assemble.
- Out (~70 incl. None): None, Slide Right, Slide Left, Spin Out 1, Sunset, Vrille, Clock wipe, Slingshot, Faulty text, Dissolve, Blow Away, Bounce Out, Spring, Blur Erase Left, Blur Erase Right, Wave out, Roll Out, Ice Rain Fade, Golden Dissolve, Fly Out, Icy Scatter, Icy Spark Fade, Ice Scatter, Dissolve Up, Dilute, Glitch, Flutter, Float Up, Exhale, Green Backspace, Blue Backspace, Flip Verbatim, Neon Collapse, Random Bounce II, Ink Print, Random Typewriter, Pop Down, Chromatic Aberration Tailing, Elastic Telescopic II, Dissipate, Shining Out, Rotate Out, Typing Cursor, Random Flash, Abstract Spin, Gold Shell-Out, Laser Cut, Trail, Flip Shrink-O, Throw Back, Two-Step Zoom, Blow Up, Merging Shadows Out, Blur to the Left II, Retro Typer, Slide Out, Blur Scrolling, Flash Scatter, Shrink and Shake, Preview Type, Knock Out, Hyperzoom, Slide Down, Jump Back, Ink Blurred, Echo Fade-Out, Fade In, Upside Down.
- Loop (~89 incl. None): None, Pulse, Wave, Wobble, Neon Flicker, Tremble, Color Glitch, Dance, Super Wavy, Random Flash, Data Distortion, Green Static, Pink Text Wave, Jiggle, Wavy Glow, Rose Jitter, Signal Glitch, Jiggly, Raster Flicker, Random Bounce, Wobble 2, Rotate, Wave 2, Super Wavy 2, Donut, Wobbly Projector 1, Wobble 3, Wave 3, Pixel Bounce, Terminal Cursor, Flare, Blue Scan Glow, Ink Print, Dual Flame Glow, Welding Glow, Blue Flame Glow, Twist, Red Liquid Glow, Aqua Glitch, Prism Bounce, Color Flame, Pink Blue Shake, Red Ember Glow, Amber Glitch, Floodlight, Red Glow Sweep, Gold Glint Pass, Prism Glitch, Scream, Blue Ghosting, Static Jitter, Teal Warp, Shout Out, Neon Text Warp, Gold Shine Pass, Current Fault, Pixel Jitter, Color Scanlines, Electric Jitter, Trailing Beating, Silver Glow, Satin Glow, Arc Flicker, Shake, Burning Outline, Iridescent Glow, Shine, Cyan Flicker, Pink Text Rift, Pink Torn Text, Image Overlay, Fire Flicker, Flame Streak, Blue Distortion, Space Flip III, Float, Heartbeat, Double Outline, Scrolling, Font Cycle, Font Shock, Text Jump Loop, Drift Up, Jubilant Loop, Resize, File In, Offset Float, Throw Down, Audio Wave, Font Beats, Flickering Shadows, Jitter, 3D Text Flip, Flicker, Seaweed Dance, Gradually Pull End, Oblique Glide, Warped Beats, Flip Neon, Doodle, Doodle II, Jump Pieces, Blocks, Converge, Space Type, Retro Jumps, VHS.
Behaviours: Type 1 (In) — typewriter entrance, letter by letter over the 0.5 s In duration, then stays fully visible. Neon Flicker (Loop) — in paused still plain white (Loop shows only during playback; flicker intermittent, still can catch "off" phase); "on" phase bright neon cyan/blue, as observed for captions. Clicking a tile seeks playhead to text clip start + starts playback, exactly as captions. Out exits not frozen in playback for text (same limit as captions); same library as caption Out entries.
Text-animation thumbnails: square tiles showing sample text "ABC123" (single letter e.g. "B" for Karaoke) on dark background — sample text, not the user's text, never a person. Still images, no auto-play/loop.

### (d) FOOTAGE animations (video clip)
Selecting a video clip shows right rail Basic, Background, Smart tools, Audio, Animation, Speed. Its Animation popup is DIFFERENT: THREE tabs — In, Out, Combo — NO Loop tab (Combo replaces Loop). Bottom row: "In and out motion duration" spinbutton (default 0.5 s) + "☐ Apply to all" checkbox. Duration set AFTER tile click sticks (3 s for Slide Right test); set before tile click is reset by the tile click.
- In (~200 incl. None): None, Red Curtains, Prism Scatter, Fireworks Spark, Neon Warp Wipe, Maroon Panels, Pixel Resolve, Neon Ring Burst, Prism Shatter, Resonant Diffusion, Slide Down, Slide Up, Slide Right, Slide Left, Cable Car Shine, Grid Starburst, Blackout Fade, Side Slide, Pixel Glitch, Color Settle, Glitch Ripple, Pastel Tunnel, Sparkler Bloom, Jagged Expand, Prism Bulge, Shaky Lens, Voxel Rain, Helix Strips, Ring Load In, Neon Pixel Pop, Prism Breakup, Frame Dive In, Old-time News, Concave Expand, Flag Unfurl, Snow Fade In, B&W Ripple, Square Bloom, Glass Line Warp, Circle Bloom, Blurred Memory, Starry Reveal, Green Vortex, Crystal Twinkle, Gentle Fire, Chevron Expand, Cross Wipe, Cable Car Wipe, Slit Gate, Blue Rings, Pillow Inflate, Spiral Unwind, Circles Align, Ice Dragon Zoom, Gold Swirl Open, Frame Cascade, Virtualscape, Snow Gondola, Gondola Glitch, Streak Swipe, Rainbow Ripples, Spiral Rewind, Curtain Lift, Cable Car Dip, Fire Portal, Liquid Swirl, Blue Orb Drop, Water Arc Wipe, Stacking In, Frost Splash, Panel Slam, Color Line Pop, Glitch Fixed, Neon Distortion, Glow Fade In, Snowflake Clear, Sparklers Flare, Neon Frame Pull, Woven Block In, Pixel Distort, Comic Panels, Carousel Expand, Rgb Pixel Pop, Prism Wave In, Magic Shockwave, Color Ring Zoom, Glitch Flicker, Spiral Glitch, Pull Apart, Color Glitch, Crystal Merge, Sparkle Tunnel, Slide By Slide, Ray Spread, Glass Scatter, Ghost Throne, Static Burst, Radiant Burst, Spiral Warp, Piecing Together, Chromatic Pull, Prism Ring Wipe, Color Ring Open, Blizzard Rush, Digital Static, Glitch Resolve, Glitch Fall, Warped Flashback, Squash Down, Rings Expand, Geode Expand, Ink Melt, Ice Shard Split, Bright Fade In, Ice Cobra Lunge, Heart Balloons, Mirror Merge, Distortion Snap, Cross Zoom, Sparkly Reindeer, Tilt Zoom Out, Slit Expand, Corner Glow, Filter Spawn, Poster Paste, Red Splash Wipe, Ocean Rise, Phone Crashout, Stripe Opening, Swoop Down, Photo Strip In, Clone Trail, Ice Tile Expand, Map Unfold, Prism Roll In, Ink Seep-In, Gift Box Pop, Photo Corner In, Tint Flash, Horse Portal, Layer Stack In, Ricochet Zoom, Print Plates In, Flashlight Shine, Quick Zoom, Hinge Swing In, Panel Turn In, Shake Slide, Photo Stack In, Card Fan In, Triangle Trace, Waves Parting, Tilt Zoom In, Badge Drop, Tile Pop In, Arcade Heart, Arc Zoom, Cube Zoom, Chain Lift, Tile Assembly, Card Stack In, Snowflake Spin, Aqua Ring Wipe, Flip & Stretch, Card Slide In, Wavy Expand, Circle Zoom In, Scan, Receipt Unroll, Polaroid Fan In, Pillow Pop In, Hungry Snake, Curved Rise, Circle Opening, Sheet Stretch, Tech Burst, Vortex Expand, Pink Melt In, Water Rings, Doodled Confusion, Aqua Spiral, Portal Opening, Blue Flash, Slow Flip-In, Aqua Halo Pulse, App Icon Expand, Energy Ring, Tetris Down, Teal Ring Grow, Liquid Focus, Aqua Ring Pulse, Retro Circus, Circle Grows, Water Ring Open, Laser Draw In, Snow Circle, Umbrella Open, Printer Print, Flame Explosion.
- Out (~200 incl. None): None, Vampire Fangs-O, Particle Spray, Spiral Pullback, Rounded Shrink, Hand Press-O, Block Crumble, Wavy Pinch, Grid Shut, Copy Slide-O, Slide Down, Slide Up, Slide Right, Slide Left, Melting Ink, Glitch Frame In, Panel Pop Out, Candy Corn-O, Tilt Shrink, Pinch Close, Lichen Close, Drag Swipe-O, Pixel Climb, Shadow Swallow, Tile Shatter, Dark Closes-I, Frame Sweep Out, Tile Dissolve, Ink Flow, Grid Fall-Out, Ink Flood, Brushed Wipe, Ink Curtain, Beam Scan-Out, Ink Drip, Ink Block Drip, Ink Line Draw, Heatmap Cut-O, Ink Swirl, Grid Erosion, Spiral Twist, Unlace Panels, Dice Sweep, Torn Strip Fade, Stack Tilt Out, Love Tile Morph, Tape Slide Out, Swing Away, Disk Rewind, Bricks Out, Ribbon Break, Hex Cells Close, Panel Fall Away, Red Laser-Out, Neon Ring Erase, Static Fade, Frequency Waves, Venetian Out, Card Into Slot, Panel Spin Out, Tilt Lift Out, Paint Splash, Static Erasure, Twist Shrink, Circle Squeeze, Quit Game, Grid Shatter, Laptop Close, Curtain Pinch, Crystal Cosmo, Circle Spin Out, Circle Skip Out, Liquid Spray, Ash Vision-O, Panel Curl Out, Center Pinch, Buckle Collapse, Harsh Heat, Panel Melt, Corner Shrink, Grid Recede, Scary VHS, Panel Collapse, Grid Partition, Cross Extend, Film Notes-Out, Ink Grid Fade, Strip Breakup, Ski Jump Launch, Ringed Vision, Press Crush, Star Recede, Trapdoor Close, Inkwash Devourer, Pinball Exit, Circle Breakup, Ink Splash Out, Torn Fabric Disappearance, Black Bloom, Snow Vortex Out, Electric Surge, Stretch Up-O, Digital Flicker, Pixel Blackout, Signal Breakup, Grid Disperse, Pixel Scatter, Signal Noise, Pixel Signal, Techo Shine, Triangle Crush, Pixel Fadeout, Prism Ray Flare, Shadow Wipe-Out, Grid Scatter, Horizon Pinch, Light Squeeze, Curtain Slide, Jagged Ink Wipe, Hole Punch Out, Candle Smoke, Mosaic Fade Out, Katana Slice, Card Rotate, Data Scanlines, Panels Shut-In, Spiral Open, Banana Peel Out, Curtain Squeeze, Wave Column-O, Laser Converge, Color Scan Down, Panel Pop-O, Laser Scan, Scan Line Down, Glitch Stripes, Lens Closed, Bubble Pop, Curved Spin Out, Frame Pull Back, Polaroid Away, Mercury Shrink, Wood Iris Close, Donut Roll Out, Pumpkin Rush OUT, Circle Zoom Out, Photo Reel Exit, Polaroid Exit, Pink Nausea, Telescope Out, Polaroid Sink, Slit Stretch, Disc Universe, Eyelid Blink, Black Wave Rise, Photo Grid Drop, Swoosh, Rust Dissolve, Grid Tiles Shut, Strip Squeeze, Pink Paint-Out, Ribbon Twist, Liquid Retract, Scale Shut, Polaroid Split, Ink Blob Sweep, Dot Grid Vanish, Tri-Cut Out, Grid Wobble, Contour Erosion, Frame Slide Out, Strip Press-O, Print Collapse, Spiral Swallow, Print Stack Out, Halloween Swallowed, Snow White Wipe, Jelly Tile Pop, Leaf Scatter, Carousel Slide, Center Close, Pointed Swirl, Ripple Spread, Fusion Spin-O, Flower Close, Pie Collapse, Ink Stain Wipe, Polaroid Group, Twist Close, Wavy Close, Ripple Pull In, Corrosion, Petal Close, Light Scatter, Circle Contract, Dynamic Dance, Cyan Arc Shrink, Glitch Vortex, Jagged Drop.
- Combo (~200 incl. None): None, Prism Sparkles, Pulse Circle, Ring Ripple, Cyan Ring Widen, Funhouse mirror 1, Cyan Shockwave, Data Melt, Pixel Sharpen, Saturated Flash, Diamond Iris, Soft Glimmer, Electric Arcs, 3D card 2, Gold Glow Arc, Gold Line Fade, Diamond Close, Traffic Frame, Polaroid Pop, Polaroid Fan, Grid Grow, Spin, Ring Slice Zoom, Panel Slide, Gold Ray Flash, Wavering Bump, Starburst Beam, Star Ray Flash, Gold Star Rays, Tile Flip, Polaroid Line, Parallel Ripple, Foil Shimmer, Dissonant Slam, Ripple Settle, Strip Assemble, Marble Dissolve, Highspeed Slide, Water Warp, Fold Smooth, Slanted Fold, Show Off, Wavy Fold, Star Ring Bloom, Iridescent Fade, Spin Loop, Cube Band Split, Audio Bars Rise, Tile Spread, Shaky Flash-up, Foil Dissolve, Fractured Split, Film Texture, Clone Array, Electric Frame, Cyan Grid Split, Light Grid Fade, Spin Zoom, Panels Open, Neon Orbit, Laser Ray Flash, Slice Shrink, Rainbow Glow, Vortex Unwind, Pink Neon Rays, 3D Panel Flip, Pink Laser Rays, Neon Rays Glow, Spark Ring, Prism Page Flip, Pixel Dissolve, Right Turn, Pixel Halo Fade, Replica Slide, Orbit Ring Fade, Sparkle Rings, Twinkle Spiral, Smartphone 1, Sparkle Scatter, Spiral Settle, Blue Star Trail, Puzzle Shuffle, Pink Star Trail, Sparkle Shine, Neon Split, Rotate Out, Cyan Scan Sweep, Laser Line Drop, Glitch Column, Crystal 1, Blue Scan Line, Glowing Tear, Jelly Resistance, Glitch Stripe, Sparkler Burst, Soft Reflection, Capsule Expand, Dot Grid Fade, Radial Opening, Hologram Rings, Dispersion, Hologram Loops, Warm Beam Sweep, Motion Streak, Flower Expand, Zoom In Blur, Shadow Flash, Motion Shake, Plank Combo, Twirl Blur, Rhythmic Zoom, Burning Wings, Glass Grids, Blazing Halo, Flame Swirl, Sparkle Fade, Cubes Reformation, House Outline, Cat Frame Fade, Radiant Pulse, Motion Gallery, Thread Lattice, Gold Mechanics, Vertical Split, Quicky Array, Graffiti Lines, Cross Squeeze, Flash Replicate, Vertical Divide, Cross Break, Rocket Reveal, Radial Beat, Umbrella Drop, Teapot Zoom, Cloud Reveal, Rotate Stretch, Crown Zoom, Voxel Smear, 8bit Squeeze, Flash Strips, Nanogram Tremor, Failed Mitosis, Liquid Stretch, View Unroll, Liquid Warp, Vertical Pull, Swirl Twitch, Panel Loop, Flash Flip, Tilted Blur, Ripple Shock, Prom Lighting, Trippy Checkerboard, Ripple Pulse, Twist Slots, Diamond Zoom, Pump Blink, Grille Shadow, Blue Beam Swipe, Shatters Reform, Pump Closer, Noir Beat, Exposure Tilt, Nanogram Shift, Split Stretch, Fiery Gas, Wavy Warp, Bisect Domino 1, Buzz Quake, Orb Warp, Winged Stacks, Dynamic Shake II, Plank Tap, Plank Wave, Hazy Wobbly, Mismatch Slice, Copy Pop-Up, Scrape Zoom, Bulging Blur, Arch Door, Realign Turn, Blur To Clear, Un-Smear, Realign Slide, Tidal Strips, Strip Wave, Grainy Blur, Panel Docking, Defocus Flare, Elastic Whirl, Stretch, Blind Wipes, Split Cut, Spawn Stack, Glow Fountain, Four Cards, Slide Loop, Sudden Thrust.
Behaviours (video clip: man white t-shirt, 00:00–00:13:27): Slide Right (In) — clearly observed with duration 3 s: whole video frame slides in from the left; at ~1/3 through the frame is ~1/3 in, man shifted right, left third black; finishes centred at 3 s. Spin (Combo) — applied (with Slide Right still on); in paused/playing stills at 00:02:00 and 00:06:12 footage upright and normal — slow continuous rotation not clearly visible in a still, or did not show at those moments — NOT confirmed. Out exit not frozen (happens at clip end 00:13:27). Clicking a footage tile seeks playhead to clip start + starts playback.
Footage-animation thumbnails: square ~65×65 tiles, sample still photo, NOT the user's clip — red cable car/gondola (In), woman in pink top (Combo), mouth with vampire fangs on orange/red (Out, Vampire Fangs-O), orange sunset/boat (Particle Spray). Still images, no auto-play/loop; many lazy grey placeholders.
IMAGE/STILL: no image/still was on the timeline, so the image-specific test was NOT performed. Elements "Photos" tab unreachable at the end (overlaid panels covered it). Inference only: a still on the timeline would use the same clip Animation popup (In/Out/Combo) as a video clip, since both are visual clips on the video track.

### (e) PREVIEW STYLE — all four panels
In EVERY panel the preview thumbnails are square STILL images that do NOT auto-play or loop: across many screenshots over ~25 minutes each thumbnail always showed the same frame. Hover-to-animate NOT tested for any panel. What each shows: Effects — sample person (man dancing white/blue shirt; woman green top), city skyline (Whiplash = New York/Empire State), duck (B.Duck); Body effects — person (man white shirt, woman green top) with the body effect applied. Transitions — sample person (man white shirt, woman, man grey) or landscape (mountain, field). Text animations — sample text "ABC123" (single letter e.g. "B") on dark background; never the user's text, never a person. Footage animations — sample still photo (red cable car/gondola, woman pink top, vampire fangs mouth, sunset/boat); never the user's clip. Thumbnails in all panels load lazily, grey placeholders until loaded. Main preview narrow portrait strip at 839×541; "Zoom to fit"/100% shows whole frame but small; 200% crops the bottom (where captions/text sit) out of view.

Method notes and limits: applying an animation tile (text or footage) seeks playhead to clip start + starts playback; clicking "None" does not start playback. "In and out motion duration" default 0.5 s; set after tile click sticks, set before is reset by tile click. "Apply to all" (unchecked default) NOT tested across multiple clips. Ruler clicks imprecise (± several seconds); Ctrl+ArrowRight steps one frame, Ctrl+ArrowLeft does not move playhead back; Space unreliable when a panel has focus, appears to restart playback from an earlier point; undo moves playhead backwards and can undo more than the last visible edit (removed the third clip). Editor layout became cluttered with Elements/Text/Effects/Transitions panels overlaid, covering the Photos tab at the end. No sign-in, export or payment; existing signed-in session used, not signed out of.

## Part 6 — Gap check: everything not yet studied (pass 5, 30 Nov 2026, 19:46–20:14 PKT, 27 min, signed-in session user9810913579853, project "202611301740", editor tab t7)

All test edits undone (template, photo, flame stock clip, Scale keyframe); clip 1's Slide Right In animation removed then restored at 3 s. Timeline back to 00:24:15.

### STEP 1 — INVENTORY (left sidebar, 11 items; right rails)
Left sidebar: Media, Templates, Elements, Audio, Text, Captions, Transcript, Effects, Transitions, Filters, Brand kit.
- Media — STUDIED (earlier): user's space library; clean state "There's nothing yet / Drag and drop your files here"; space holds Videos (Video 1.mp4 00:07, Video 2.mp4 00:07), Images (Image 2.png, Image 1.png), Text presets (Preset 2, Preset 1), Adjustment presets (Preset 2, Preset 1), Stickers (Sticker 1.png, Sticker 2.png), Music (Music 1.mp3 04:26, Music 2.mp3 00:35).
- Templates — MISSED → (f). Elements — MISSED → (b). Audio — MISSED → (e), tabs Music, Sound effects. Text — STUDIED (pass 4); Presets tab re-confirmed (g). Captions — STUDIED (passes 1–3). Transcript — STUDIED (auto-captions diagnostics). Effects — STUDIED (pass 4). Transitions — STUDIED (pass 4). Filters — MISSED → (c). Brand kit — MISSED, inventoried only: "Keep your brand consistent across every video. Explore Brand Kit free during free trial." + Create button; trial/upsell panel, not a creative tool.
Right rails: video clip — Basic, Background, Smart tools, Audio, Animation, Speed (+ Overlay contextually). Basic, Background, Smart tools, Animation, Speed, Mask, Keyframes were MISSED → (g). Clip's own Audio rail item not separately deep-dived; Audio left-rail panel studied in (e). Text/caption clip — Presets, Basic, Text to speech, AI avatars, Animation; Presets tab MISSED → confirmed (g). Sticker/overlay clip — Basic, Animation. Image/photo clip — Basic, Background, Smart tools, Animation (no Audio, no Speed).

### (a) STICKERS (inside Elements, fourth section, "View all"; NOT a left-rail item)
Browser: search "Search stickers"; chips: emoji, New Year, mosaic, arrow, love, border, butterfly, white, emoji pack, black.
Categories (10): Trending, Black Friday, Christmas, Vision Board, Classic, Animal Meme, Hits, B.Duck, Nailoong, Free Fire.
Trending grid first rows (tiles have no text names — described by image): dark cloud with rain/lightning; red "SUBSCRIBE" button with hand cursor; white swirl / whipped-cream dollop; red square with white X; yellow rose; blue down arrow; blue feather/leaf; green checkmark with hand; pink paper plane; green monstera leaf; yellow comic burst "YES!"; white "OK" speech bubble; two hands holding a red +; yellow thumbs-up; pink/magenta arrow curving up-right; red speech bubble "No"; golden sparkler; pink curved arrow pointing left; green robot face with checkmark; red pixel/8-bit heart; red plus; blue arrow right; orange up arrow; rainbow/pixel heart; red squiggle; white cloud with yellow sun (grid scrolls further).
Black Friday first row: card/envelope with red heart, "BLACK FRIDAY" badge ×2, dark heart with pink ribbon. Christmas first row: "MERRY CHRISTMAS" badge (teal, snowman), pink Christmas tree, pink bow, pink candy cane.
Applied: DRAGGING the red "SUBSCRIBE" sticker (Trending, first row, second tile) onto the timeline created a short pink sticker clip on an overlay track (~1–1.5 s). Dragging the white swirl sticker onto the preview produced no visible change. Sticker clip's right rail is Basic + Animation only. Its Basic panel is Transform only — Scale (placed SUBSCRIBE sticker read 48%), Position X 0 / Y 0, Rotate 0° — no Mask, Colour adjustment, Blend or Stabilise sections.
Preview style: sticker tiles are square black tiles (~70×70 px) showing a small graphic; most carry a small purple diamond (Pro badge) top-left; still images, do not auto-play or loop; hover-to-animate not tested.
Behaviour: SUBSCRIBE sticker is a static graphic (red button with hand cursor) placed as a short still overlay; no motion seen in any captured preview frame. LIMITATION — not a watched full-playback verdict: clip 1's Slide Right entrance (3 s) holds the preview black for the first 3 s, the sticker clip is only ~1.5 s long, and ruler seeking is imprecise (± several seconds), so the playhead could not reliably land inside its span. Whether some stickers are animated (e.g. the sparkler) is NOT established. The sticker clip is tiny on the timeline and could not be re-located reliably after the template undo, so its later presence is also not verified.

### (b) ELEMENTS (separate from Stickers)
Sections: Stock videos, Photos, AI avatars, Stickers, each with "View all". Panel tabs: all / video / photo / digitalHuman / sticker. Search "Search elements"; chips: black, New year resolution, white, background.
Stock videos (sample tiles with durations): 00:01 (TV colour-bars test pattern), 00:31 (flame/fire), 00:11 (wedding couple in a garden), 00:06 (city skyline), 00:03 (sunset), 00:15 and more below. Behaviour: CLICKING the 00:31 flame tile showed a "Loading..." toast and the clip was then placed on the timeline at the playhead as a 30-second clip labelled "video clip 00:30:01", total 00:24:15 → 00:54:16 (undone with Ctrl+Z). Dragging a stock tile onto the timeline also places it (earlier passes). So a stock-video click is not instant — it loads, then inserts at the playhead.
Photos (sample tiles): city skyline at dusk with a tall tower, red boat on turquoise water, tacos/food, a street scene, a white fluffy dog. Behaviour: CLICKING the city-skyline photo inserted it at once at the playhead as a 5-second clip labelled "Wonderf..." (truncated), total 00:24:15 → 00:29:15 (undone). Photo clip's right rail: Basic, Background, Smart tools, Animation (no Audio, no Speed).
AI avatars (5 shown): Victoria_Walking_2, Victoria_Holding_phone_2, Victoria_Walking_1, Victoria_Standing_5, Victoria_Standing_4 (same woman "Victoria", different poses/outfits). Behaviour: CLICKING "Victoria_Walking_2" placed nothing on the timeline (no clip, no dialog; the only timeline change in that step was the flame stock clip finishing its load). How an avatar is added — drag, or a script/voice setup step — NOT confirmed.
Stickers: as in (a); added by dragging onto the timeline.

### (c) FILTERS
Categories (10), each with 10 entries:
- Featured: Summer Mood, Fairytale Picnic, Chestnut Fluff, Sensual Gloom, Tan, Ma-cat-roni, Teen Diary, Phantom Spring, Inception, Austen Romance.
- Christmas: Italian Summer, Polar Sparkle, Toasty Xmas, Old Xmas Vogue, Regency Gold, Dusk Stars, Pinegreen Night, Teen Diary, Neon Fire, Hollywood Past.
- Hits: Cream, Hollywood Past, Burgundy, Roman Holiday, Pale Mist, Bronze Highlight, Carbon Summer, Antique Exposure, Somber Picnic, Summer Soda.
- Life: Autumn, Cold Olive, Frosty Auburn, Fall Negative, May, Airy Teal, Soft Fall, Rust Amber, Gingerbread, Filmic Red.
- Landscape: Haunted Shade, Soft Gray, Deep Ocean, Shade, Soft Paradise, Fuji, Fresh Glow, Dark Frame, Retro Fisheye, Clear.
- Portrait: Cold, Soft Throwback, Soft Mist Blue, Airy Soft Glow, Red Tea, Foggy Soft, Tokyo Soft, Taro, Glowing Frame, Morning Light.
- Mono: BW 1, Old B&W, Street B&W, Slate B&W, Brown, B&W Glow, Gritty B&W, Soft B&W, Fade, Cool B&W.
- Movies: Dunkirk, Amber Street, Autumn Film, Maroon Blur, Scent, Shadow Trail, Coastal Cruise, Sun-kissed Drive, Inception, Pastel Pink.
- Retro: Film, Halo Fringe Peel, Muted Peel, Vintage Peel, 1980, Cyan-toned Peel, Low-key Peel, Blue-toned Peel, VHS II, Muted Sage Peel.
- Tools: Enhance, 4K, HD Upscale, Quality Restoration, Night-view Color, HD Cam 2, HD Pet.
Mechanism: CLICKING a filter tile does NOT apply it (Summer Mood click and BW 1 click did nothing); DRAGGING the tile onto the preview DOES apply it to the selected clip. Behaviours: BW 1 (Mono) — footage turns black-and-white, clean grayscale. Dunkirk (Movies) — footage darker, moodier, desaturated, high-contrast war-film look, still in colour. A second filter drag (Amber Street, Movies) did NOT visibly replace BW 1 — preview stayed black-and-white; Ctrl+Z removed BW 1 (preview back to colour) and Dunkirk then applied cleanly. Both filters removed with Ctrl+Z afterwards; clip back to normal colour.
Preview style: filter tiles are square (~74×74 px) showing a sample photo with the filter's look applied (a woman, a dog, a dessert, a Christmas tree, a black-and-white photo); still images, do not auto-play, load lazily, sometimes grey placeholders or fail to decode.

### (d) ADJUST (selected video clip's right-rail Basic panel, "Color adjustment")
Row: Basic, HSL, Curves, with ">" to open. Popup has three tabs, "Apply to all" at the bottom of each.
- Basic tab: AI color correction (switch, off); Color — Saturation, Temperature, Hue; Lightness — Brightness, Contrast, Shine, Highlight, Shadow; Effects — Sharpness, Vignette, Fade, Grain; each a slider plus spinbutton, all default 0. Slider range −50 to +50 (a fill of −100 for Saturation clamped to −50). Behaviour tested: Saturation −50 made the preview black-and-white (confirmed after closing the popup); reset to 0 (clip back to normal colour). Transient toast "Couldn't add adjustment preset" with a Retry button appeared while adjusting, ignored.
- HSL tab: row of 8 colour swatches (red, orange, yellow, green, cyan, blue, purple, pink) plus Hue, Saturation, Lightness sliders for the chosen colour; "Apply to all".
- Curves tab: presets Custom (selected), Lighten, Darken, Fade, Contrast, Cool tone, Warm tone, Vintage, plus an "RGB curves" graph editor; "Apply to all".
Basic panel for a video clip also contains: Mask (None, with ">"), Blend (Mode combobox, default Normal; Opacity slider + spinbutton, 100), Stabilize (switch off; "Reduce image noise" with "Free" switch; "Remove flicker" with "Free" switch), Transform (Scale slider + spinbutton 100, Position X 0 / Y 0, Rotate 0°).

### (e) AUDIO (left rail; tabs Music and Sound effects)
Music tab: search "Search music"; chips: background music, phonk, Happy New Year, tiktok, happy, hip hop, love, sad, funny, rap. Category tiles (image tiles, no text names): RECOMMEND, POP, R&B, HEALING, WARM, HIGH TEMPO, PROMISING, MARKETING, TRAVEL and more. Recommended grid (16 tracks): Sunrise 00:31 · BCD Studio; Lazy Sunday 01:26 · BCD Studio; Dj Terlalu Bass... 00:39 · Om tabitha group; Calm background music with acoustic guitar and saxophone 03:20 · ame; Breaking News... 02:45 · SAKUMAMA; Drake style/HIPHOP beat 02:43 · Burning Man; Lofi hiphop... 03:22 · IWAI Noriko; Golden Hour (Cover) 03:04 · Hamishkun; Hip Hop Background 01:25 · Pavel; Clean and motivated corporate background 02:43 · MaxRecStudio; Suspense horror piano 03:09 · takaya; Creepy horror background 01:46 · howlingindicator; Cafe Study Work Lofi Chill 01:30 · Tana Music; Trap hip hop dark beat 03:06 · Ninja_Muzik_Tokyo; Positive background music 03:04 · earbrojp; Epic Motivation 02:25 · Big Dreams.
Sound effects tab: search "Search sound effects"; chips: vine boom, boom, explosion, woosh, glitch, scream, beep, bruh, gasp, wow. Category tiles: PERFORMANCE, LAUGH, FIGHT, MECHANICAL, MAGIC, INSTRUMENTAL and more. Recommended (sample): Magic reveal 00:02 · BCD Studio; Explosion sound 00:23 · CanonCable; Click_Mouse_Click_02(864360) 00:01 · Destiny; Male scream(52593) 00:03 · Killy; Beep sound Self-regulation sound (~0.3 s)(868131) 00:01 · amuri; Pop. Sound to open the lid, stopper, cap (high) 00:01 · MANURE SOUND; Woosh 00:01 · BCD Studio; Explosions, Cannons, Bombs, Boom SE(1378087) 00:03 · blueberry22359; Cheers Yay 02-2 (high short solo)(1496172) 00:02 · OtoLogic; Glitch sound that matches the sound logo(1123876) 00:01 · Y8MD; Swish 00:01 · BCD Studio; Audience gasp 00:01 · SAMP; Simple scream(817535) 00:04 · S_R; Ding 00:02 · BCD Studio; Mouse click (single) 00:01 · Pad; Money Chakin(1184192) 00:01 · Core.
Behaviour: CLICKING a track/effect row starts a PREVIEW in the row — a pause button appears, with a progress slider (current/total time), a bookmark icon and a "+" (add to timeline). Tested: Sunrise (00:31, BCD Studio) — preview played, progress advanced to 00:13 during an 8-second listen. Woosh (00:01, BCD Studio) — preview played once and finished (00:01/00:01). The browser's audio transcript does not characterise music or effects (it only transcribes speech; the Sunrise listen returned only "[0:00]."), so tracks are described from titles, artists and durations, not from audible characterisation. No separate Voiceover tab in the Audio panel; voiceover is via "Text to speech" in the text/caption right rail.

### (f) TEMPLATES (left rail)
Sections: For You (with a Change button), Editor's Picks, New Year, Logo reveal, Intro, Outro, Daily VLOG, Travel VLOG, Gaming, Fitness, Collage, Slideshow, Promo, Business 16:9, Course Promo, Student, Christmas, Christmas Promo, Business, Premium, Graduation, Lifestyle, TikTok, Aesthetic, Lyrics, Velocity, Friends, Memes, Effects, Celebrate, Fandom, Christmas. Each has "View all". Template tiles carry durations (00:05–00:52; For You showed 00:18, 00:05, 00:40, 00:52, 00:29, 00:14, 00:09). Tiles are video thumbnails (sample images: a woman, a man in a green shirt, a woman in a green dress, a red flower/tree, a golden trophy, a makeup/beauty image, a field of red flowers).
Behaviour: CLICKING a template tile applies it immediately — no preview dialog first. The first "For You" template (00:18) was APPENDED to the timeline as a self-contained clip labelled "Template VERSI 2 · 00:18", total 00:24:15 → 00:42:25; it carries an "Edit template" button (also in the toolbar). "Edit template" opens template-editing mode: left panel becomes an upload area ("There's nothing yet / Drag and drop your files here") and the template clip reads "18.3s" and "Add 4 videos" — the template is a pre-built 18.3-second sequence with 4 video placeholders to fill with your own media. The template addition was undone with Ctrl+Z (total back to 00:24:15) and template edit mode exited with Back; nothing confirmed or applied permanently.

### (g) OTHER MISSED PANELS
- Speed (video clip right rail): two tabs, Normal and Curve. Normal — Speed slider (1x) with spinbutton, Duration (13.9 s for clip 1) with spinbutton, a Pitch switch and a Smooth slow-mo switch. Curve — 8 preset tiles: None, Custom, Montage, Hero, Bullet, Jump Cut, Flash In, Flash Out, each showing a small curve-graph icon, plus a Smooth slow-mo switch. No curve applied (not tested beyond opening the panel).
- Mask (Basic panel, "Mask: None"): 7 shapes — None, Horizontal, Mirror, Circle, Rectangle, Heart, Stars — shown as icon tiles with a Done button. None kept (Done with None selected, no change).
- Keyframes (Basic panel, Transform): each Transform property — Scale, Position, Rotate — has a small diamond (◇) button at the right end of its row. Behaviour tested: clicking the Scale diamond added a keyframe at the playhead (diamond outline ◇ → filled ◆, Scale stayed 100%); one Ctrl+Z removed it (diamond back to outline). Move the playhead, change the value and a further keyframe is created; the value interpolates between keyframes.
- Background (video clip right rail; canvas fill behind a clip): three icon tabs. Colour — "Background color" picker with a black swatch, Recents, Brand Color and Recommended swatches, plus "Apply to all". Blur — four blur levels (0.0625, 0.375, 0.75, 1) shown as blurred hot-air-balloon tiles, plus a "no blur" option, plus "Apply to all". Pattern — a large library of 218 background image/pattern tiles (themed: Christmas, Thanksgiving, Harry Potter houses — Slytherin, Ravenclaw, Hufflepuff, Gryffindor — textures, snow, clouds, hand-drawn, cherry blossom, water ripples, gradients, Valentine's, New Year, Halloween, back-to-school, Songkran, news, BG1–BG9), plus "Apply to all". Tiles load lazily, grey placeholders.
- Smart tools (video clip right rail): five tools — Retouch ("Use retouch to enhance beauty in various aspects."); Remove background ("Remove backgrounds in videos and photos.", Pro diamond badge); Relight ("Enhance lighting in your videos effortlessly.", Pro badge); AI movement ("Add dynamic camera movements to your videos with AI."); Optical flow ("Make your video smoother by generating intermediate..."). None applied. A "Retouch" item also appears in the right rail contextually.
- Text Presets tab (text clip right rail): rail confirmed as Presets, Basic, Text to speech, AI avatars, Animation. The Presets panel is the same Presets panel as for captions (first pass: Styles and Templates tabs, pangram "THE QUICK BROWN FOX" tiles); brief confirmation only.
- Overlay: an "Overlay" item also appears in the video clip's right rail contextually; NOT deep-dived.

### WORKING NOTES (observed in this pass)
- Applying a caption/text/footage animation tile seeks the playhead to the clip start and starts playback; clicking "None" does not start playback. Clicking an animation tile to restore clip 1's Slide Right In re-applied it at duration 3.0 s (spinbutton read "3").
- The Circle 2 transition at the 00:13:27 join was seen mid-frame as a growing circle/iris, and the man in the brown jacket appeared upside down in it — confirming the Spin (Combo) animation on clip 1 rotates the footage continuously.
- The on-screen transport play button is intermittently [disabled]; Space toggles play/pause reliably when the timeline has focus. Ruler clicks are imprecise (± several seconds) and their clickable strip sits at the ruler-label row, not above it. Undo (Ctrl+Z) can undo more than the last visible edit and moved the playhead.
- Panels stack in the DOM when left-rail items are clicked in succession; reloading the editor clears them and the timeline survives as a cloud draft.

### LIMITATIONS
- Stickers: whether stickers animate in the preview was not established by a watched full playback (see (a)); the AI-avatar add method was not confirmed (see (b)); the music/sound-effect character could not be described from audio (see (e)); Brand kit was inventoried only; no curve preset, mask shape, Smart tool or Background option was applied (panels opened and listed, not applied).
- Earlier passes' standing limits still apply: auto captions returned zero captions on four runs (reason not confirmed); no export, publication or payment; the user-created signed-in session was used as instructed and was not signed out of.

## Part 7 — Loose ends: Overlay, AI avatars, sticker animation, applied Curve/Mask/Background/Smart tools, Brand kit, text-to-speech (pass 6, 30 Nov 2026, 20:48–21:15 PKT, 27 min, signed-in session user9810913579853, project "202611301740", editor tab t7)

Timeline 00:24:15. No export, no payment, no sign-in or sign-out. Cleanup: timeline back to 00:24:15; clip 1's Slide Right (In) restored at 3.0 s; Circle mask removed; Background pattern cleared; Victoria avatar clip and fresh heading clip deleted. Two small sticker clips (sparkler + SUBSCRIBE) may still be on the overlay track at the start; persistence not verified (tiny, playhead could not be placed reliably inside their brief spans).

### (a) OVERLAY — NOT CONFIRMED / NOT OPENABLE IN THIS SESSION
A video clip's right rail normally has exactly six items — Basic, Background, Smart tools, Audio, Animation, Speed — with no Overlay. An "Overlay" entry does appear intermittently in the DOM as a seventh rail item (after Speed) and as a toolbar button below the preview (overlapping-rectangles icon) that shows an "Overlay" tooltip on hover. Every attempt to click the rail item returned "not_visible" (rendered off-screen in the narrow 839 px window), and clicking the toolbar icon opened no panel. Contents could not be listed. Layout/access limitation in this session, NOT evidence the panel does not exist.

### (b) AI AVATARS — ADD METHOD CONFIRMED
DRAGGING Victoria_Walking_2 onto the timeline does nothing (total stays 00:24:15, no clip added). CLICKING Victoria_Walking_2 adds it at once as an overlay clip ("Vic...") on a track above the video track at the playhead (00:16:00); its right rail is AI avatars, Basic, Audio, Animation, Speed. The avatar clip's "AI avatars" panel has two tabs. Script: textbox "Enter your script in English" (default "Hey, good to see you", 20/1000 characters), a voice/language combobox, a "Split to captions" checkbox, an "Apply to all" checkbox, and an "Apply" button carrying a Pro badge. Settings: "Appearance" (Victoria_Walking_2, with ">" to change the avatar), "Frame" (Full body, Half body, Close up, Circle frame), a "Remove background" switch, an "Apply to all" checkbox, and an "Apply" button carrying a Pro badge. The "Apply" button is Pro-gated — not clicked. The avatar does NOT appear in the preview until a script is applied/generated; it is a placeholder clip. Test avatar clip deleted afterwards.

### (c) DO STICKERS ANIMATE? — WATCHED VERDICT: STATIC ON THE EVIDENCE, WITH A CAVEAT
Clip 1's Slide Right entrance was removed first (In set to None) so the preview at 00:00 was not black; restored afterwards. A golden sparkler sticker (Trending grid, row 5, column 1) dragged onto the timeline created a short pink sticker clip on the overlay track at ~00:02:16; dragging the same tile onto the preview did nothing (no sticker appeared, no new clip) — same as the white swirl in the gap-check pass. In every frame captured — paused stills at 00:00:07, 00:00:14, 00:01:15, 00:02:16, 00:03:03, 00:03:05, 00:03:10, 00:06:15, 00:11:24, 00:12:25, 00:13:04, and during playback at 00:03:19 — neither the sparkler nor the red "SUBSCRIBE" sticker was visible in the preview; the preview showed only the video frame. The sticker tiles are still images and the sticker clip is a short (~1.5 s) overlay. On this evidence the sparkler presents as a STATIC image overlay (no motion, sparkle burst or movement observed in any frame, paused or during playback). CAVEAT: the preview did not composite overlay clips into the frames captured in this session — the "Add heading" text, known to be on the timeline, was also absent from the same stills — so "static" is NOT presented as a confirmed property of the sticker file itself.

### (d) APPLY, ONE OF EACH
- Speed Curve (Montage): NOT APPLIED / NOT CONFIRMED. Clicking a Speed Curve preset tile (Montage, then Hero, single click and double-click) does not select or apply it — "None" remained the highlighted curve after every click and after closing and reopening the Speed panel. No speed change observed; clip duration stayed 00:24:15. The Normal-tab Speed slider is a separate control and was not changed.
- Mask (Circle): APPLIED AND OBSERVED. Basic → Mask → Circle: the video frame is cropped to a circle/oval, showing only the central circular region of the footage (the man's face and shoulder) with the rest of the frame black; confirmed in the preview at 00:11:17. Removal: Mask → None → Done did not stick (Mask still read "Circle"); one Ctrl+Z removed it and the preview returned to the full rectangle.
- Background, Blur level 0.375: APPLIED (tile selected, teal outline). Visible result: the canvas around the portrait video remained a soft white in the still — the blur of this bright, mostly-white footage is not distinguishable from a plain light background in a paused frame. No clear visible change.
- Background, Pattern tile (Christmas 16): APPLIED (tile clicked). Visible result: the canvas around the portrait video remained white/empty — no Christmas pattern was visible in the editor preview. No clear visible change. The Pattern was cleared afterwards with the "no pattern" (circle-slash) tile; the Blur setting was superseded by the Pattern and is not the active background type.
- Smart tool: NO SMART TOOL COULD BE APPLIED IN THE WEB EDITOR. Remove background and Relight carry a purple-diamond Pro badge. Optical flow ("Make your video smoother by generating intermediate frames.") and AI movement ("Add dynamic camera movements to your videos with AI.") are desktop-only — clicking either opens a small popup whose only action is "Open in desktop app"; not clicked (would launch or fetch the desktop app). Retouch was not opened. Note: after using Optical flow, the Smart tools rail item reopens the last-used tool (Optical flow) rather than the list; the "<" back arrow in that popup returns to the Smart tools list.

### (e) BRAND KIT
The Brand kit panel (left rail, bottom item) is a single card reading "Brand kit — Keep your brand consistent across every video. Explore Brand Kit free during free trial." with one teal "Create" button. No brand assets, colours, fonts or logos are listed — creating a kit is gated behind the free trial. "Create" not clicked, to avoid starting a trial or Pro flow.

### (f) TEXT-TO-SPEECH AND AI AVATARS TABS (TEXT CLIP RIGHT RAIL)
A text clip's right rail is Presets, Basic, Text to speech, AI avatars, Animation. (A fresh "Add heading" clip at 00:10:14 was added to select one, because the earlier heading clip could not be selected reliably from the thin text track; the fresh clip was deleted afterwards.)
- Text to speech: a popup with a Category combobox (Trending); Voices on the Basic tab — Adam, Bill Jones, Cowboy Bob, Josh, Myra, Valentino, Natasha, Scarlett, Michael; tabs Basic and Custom Free; a "Commercial use" switch; a "Sync speech and text" checkbox; "Customize voice — Instantly create a voice with a 5 – 30s recording" (a yellow coach-mark tooltip appeared; dismissed with OK, no recording started); and "Apply to all". No speech was generated.
- AI avatars (text clip): a large character picker — Victoria, Dan, Eve, Aria, Kai, Mia, Eric, Dom, Refa, Justin, Yozi, Grace, Shark, Camila, Maia, Esther, Pedro, Mido, Julia, Alena — with poses Standing / Sitting / Walking / Holding phone, plus Christmas variants (Victoria-Christmas, Camila-Christmas); an "Apply to all text" checkbox (checked); and an "Add" button carrying a Pro badge (disabled until a character is chosen) — not clicked. This is a different panel from the placed avatar clip's Script/Settings panel in (b).
